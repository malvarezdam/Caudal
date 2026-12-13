//! Avisos dentro de la app y actividad reciente.

use crate::data::Data;
use crate::format::format_date;
use crate::i18n::{Lang, texts};
use crate::views::Tone;
use caudal_core::hlc::HlcParts;
use caudal_core::model::{Hlc, SyncMeta, Transaction};
use chrono::NaiveDate;
use uuid::Uuid;

/// Pantalla a la que lleva un aviso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeTarget {
    Debts,
    Plans,
    Investments,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Notice {
    pub text: String,
    pub tone: Tone,
    pub target: NoticeTarget,
}

/// Cuotas vencidas o que vencen en 3 días, presupuestos excedidos y precios
/// que no se actualizan. Las alertas de precio y los periódicos por confirmar
/// tienen su propia tarjeta.
pub fn notices(data: &Data, today: NaiveDate, lang: Lang) -> Vec<Notice> {
    let t = texts(lang);
    let mut out = Vec::new();
    for day in crate::recurring::upcoming(data, today, 3, lang) {
        for item in day
            .items
            .into_iter()
            .filter(|item| item.detail != t.recurring)
        {
            let when = if item.detail == t.overdue {
                t.overdue.to_lowercase()
            } else {
                format!("{} {}", t.due_soon, day.date_text)
            };
            out.push(Notice {
                text: format!("{}: {} · {when}", item.title, item.amount_text),
                tone: if item.detail == t.overdue {
                    Tone::Negative
                } else {
                    Tone::Neutral
                },
                target: NoticeTarget::Debts,
            });
        }
    }
    for budget in crate::planning::budgets_view(data, today, lang) {
        if budget.over && !budget.inactive {
            out.push(Notice {
                text: format!(
                    "{}: {} ({} / {})",
                    t.budget_over, budget.title, budget.spent_text, budget.limit_text
                ),
                tone: Tone::Negative,
                target: NoticeTarget::Plans,
            });
        }
    }
    let stale: Vec<String> = crate::investments::portfolio_view(data, today, lang)
        .positions
        .into_iter()
        .filter(|position| {
            position
                .price_note
                .as_deref()
                .is_some_and(|note| note.starts_with(t.price_stale))
        })
        .map(|position| position.name)
        .collect();
    if !stale.is_empty() {
        out.push(Notice {
            text: format!("{}: {}", t.prices_stale, stale.join(", ")),
            tone: Tone::Neutral,
            target: NoticeTarget::Investments,
        });
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Created,
    Edited,
    Deleted,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ActivityView {
    pub id: Uuid,
    /// Milisegundos UTC del cambio.
    pub millis: u64,
    pub when: String,
    pub action: Action,
    pub action_label: &'static str,
    pub kind_label: &'static str,
    pub label: String,
}

fn millis(stamp: &Hlc) -> u64 {
    HlcParts::decode(stamp).map_or(0, |parts| parts.millis)
}

/// Milisegundos de creación de un UUID v7.
fn created_millis(id: Uuid) -> Option<u64> {
    let (seconds, nanos) = id.get_timestamp()?.to_unix();
    Some(seconds * 1000 + u64::from(nanos) / 1_000_000)
}

fn when(millis: u64, utc_offset_minutes: i32, lang: Lang) -> String {
    let local = millis as i64 + i64::from(utc_offset_minutes) * 60_000;
    chrono::DateTime::from_timestamp_millis(local)
        .map(|moment| {
            format!(
                "{} {}",
                format_date(moment.date_naive(), lang),
                moment.format("%H:%M")
            )
        })
        .unwrap_or_default()
}

/// Etiqueta de un cambio, sin formatear hasta saber que se muestra.
enum PendingLabel<'a> {
    Transaction(&'a Transaction),
    Text(&'a str),
}

/// Un cambio candidato a aparecer en la actividad.
struct Candidate<'a> {
    id: Uuid,
    changed: u64,
    deleted: bool,
    kind_label: &'static str,
    label: PendingLabel<'a>,
}

fn candidate<'a>(
    meta: &SyncMeta,
    kind_label: &'static str,
    label: PendingLabel<'a>,
) -> Candidate<'a> {
    Candidate {
        id: meta.id,
        changed: millis(&meta.updated_at),
        deleted: meta.deleted_at.is_some(),
        kind_label,
        label,
    }
}

/// Los últimos cambios del usuario, del más reciente al más antiguo. El id
/// (UUID v7) dice cuándo se creó cada registro y `updated_at` cuándo cambió;
/// lo generado solo (ocurrencias de periódicos) no aparece.
pub fn activity(
    data: &Data,
    limit: usize,
    utc_offset_minutes: i32,
    lang: Lang,
) -> Vec<ActivityView> {
    let t = texts(lang);
    let mut items: Vec<Candidate> = Vec::with_capacity(data.transactions.len() + 256);
    items.extend(
        data.transactions
            .iter()
            .map(|tx| candidate(&tx.meta, t.transactions, PendingLabel::Transaction(tx))),
    );
    items.extend(
        data.accounts
            .iter()
            .map(|a| candidate(&a.meta, t.accounts, PendingLabel::Text(&a.name))),
    );
    items.extend(
        data.categories
            .iter()
            .map(|c| candidate(&c.meta, t.categories, PendingLabel::Text(&c.name))),
    );
    items.extend(data.debts.iter().map(|d| {
        let name = data
            .contact_name(d.contact_id)
            .or(d.description.as_deref())
            .unwrap_or(t.direction(d.direction));
        candidate(&d.meta, t.debts, PendingLabel::Text(name))
    }));
    items.extend(
        data.goals
            .iter()
            .map(|g| candidate(&g.meta, t.goals, PendingLabel::Text(&g.name))),
    );
    items.extend(
        data.assets
            .iter()
            .map(|a| candidate(&a.meta, t.investments, PendingLabel::Text(&a.name))),
    );
    items.extend(data.rules.iter().map(|r| {
        candidate(
            &r.meta,
            t.recurring,
            PendingLabel::Text(r.name.as_deref().unwrap_or("")),
        )
    }));
    items.extend(
        data.category_rules
            .iter()
            .map(|r| candidate(&r.meta, t.rules_title, PendingLabel::Text(&r.pattern))),
    );
    items.extend(
        data.templates
            .iter()
            .map(|r| candidate(&r.meta, t.templates_title, PendingLabel::Text(&r.name))),
    );
    for item in &data.trash {
        let kind_label = match item.record.table {
            caudal_sync::Table::Transactions => t.transactions,
            caudal_sync::Table::Accounts => t.accounts,
            caudal_sync::Table::Categories => t.categories,
            caudal_sync::Table::Debts => t.debts,
            caudal_sync::Table::Assets | caudal_sync::Table::Trades => t.investments,
            _ => t.trash,
        };
        items.push(Candidate {
            id: item.record.id,
            changed: millis(&item.record.updated_at),
            deleted: true,
            kind_label,
            label: PendingLabel::Text(&item.label),
        });
    }

    items.retain(|item| item.changed != 0);
    items.sort_by(|a, b| b.changed.cmp(&a.changed).then(a.id.cmp(&b.id)));
    items.dedup_by_key(|item| item.id);
    items.truncate(limit);
    items
        .into_iter()
        .map(|item| {
            let action = if item.deleted {
                Action::Deleted
            } else if created_millis(item.id)
                .is_some_and(|created| item.changed.abs_diff(created) < 5_000)
            {
                Action::Created
            } else {
                Action::Edited
            };
            let label = match item.label {
                PendingLabel::Transaction(tx) => {
                    let view = crate::views::transaction_view(data, tx, lang);
                    format!("{} · {}", view.title, view.amount_text)
                }
                PendingLabel::Text(text) => text.to_owned(),
            };
            ActivityView {
                id: item.id,
                millis: item.changed,
                when: when(item.changed, utc_offset_minutes, lang),
                action,
                action_label: match action {
                    Action::Created => t.created,
                    Action::Edited => t.edited,
                    Action::Deleted => t.deleted,
                },
                kind_label: item.kind_label,
                label,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::{AccountForm, TransactionForm};
    use caudal_core::hlc::HlcParts;

    fn stamp(millis: u64) -> Hlc {
        HlcParts {
            millis,
            counter: 0,
            node: 1,
        }
        .encode()
    }

    #[test]
    fn creado_editado_y_generado() {
        let mut data = Data::default();
        let mut account = AccountForm {
            name: "Banco".into(),
            ..AccountForm::new(&data)
        }
        .validate(data.user_id, Lang::Es)
        .unwrap();
        let created = created_millis(account.meta.id).unwrap();
        account.meta.updated_at = stamp(created + 10);
        data.accounts.push(account);
        let today = NaiveDate::from_ymd_opt(2026, 11, 12).unwrap();
        let mut tx = TransactionForm::new(&data, today);
        tx.amount = "10".into();
        let mut tx = tx.validate(&data, data.user_id, Lang::Es).unwrap();
        tx.meta.updated_at = stamp(created + 3_600_000);
        data.transactions.push(tx);
        let mut generated = data.transactions[0].clone();
        generated.meta.id = Uuid::now_v7();
        generated.meta.updated_at = stamp(0);
        data.transactions.push(generated);

        let list = activity(&data, 10, 0, Lang::Es);
        assert_eq!(list.len(), 2, "lo generado no aparece");
        assert_eq!(list[0].action, Action::Edited);
        assert_eq!(list[1].action, Action::Created);
        assert_eq!(list[1].kind_label, "Cuentas");
    }

    #[test]
    fn limite_orden_y_etiqueta_de_movimientos() {
        let mut data = Data::default();
        let mut account = AccountForm {
            name: "Banco".into(),
            ..AccountForm::new(&data)
        }
        .validate(data.user_id, Lang::Es)
        .unwrap();
        account.meta.updated_at = stamp(1);
        data.accounts.push(account);
        let today = NaiveDate::from_ymd_opt(2026, 11, 12).unwrap();
        for (i, offset) in [1_000u64, 3_000, 2_000].into_iter().enumerate() {
            let mut form = TransactionForm::new(&data, today);
            form.amount = format!("{}", 10 + i);
            let mut tx = form.validate(&data, data.user_id, Lang::Es).unwrap();
            let created = created_millis(tx.meta.id).unwrap();
            tx.meta.updated_at = stamp(created + 3_600_000 + offset);
            data.transactions.push(tx);
        }

        let list = activity(&data, 2, 0, Lang::Es);
        assert_eq!(list.len(), 2, "respeta el límite");
        assert_eq!(list[0].id, data.transactions[1].meta.id);
        assert_eq!(list[1].id, data.transactions[2].meta.id);
        assert!(list.iter().all(|item| item.label.contains(" · ")));
        assert!(list.iter().all(|item| item.action == Action::Edited));
    }
}
