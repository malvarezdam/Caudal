//! Deudas, pagos y gastos compartidos: formularios y vistas.
//!
//! El dinero que entra o sale por una deuda se registra como ajuste de saldo:
//! mueve la cuenta, pero no cuenta como ingreso ni gasto del mes.

use crate::data::Data;
use crate::format::{amount_for_input, currency_decimals, format_date, format_money};
use crate::forms::{FormError, amount, currency, meta, optional_amount, optional_text};
use crate::i18n::{Lang, texts};
use crate::views::Tone;
use caudal_core::debts::{DebtSummary, replan, split_installments, summarize_debt};
use caudal_core::model::{
    Contact, Debt, DebtDirection, DebtInstallment, DebtPayment, Transaction, TransactionKind,
    TransactionStatus,
};
use caudal_core::money::{Currency, Money};
use chrono::{Months, NaiveDate};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use uuid::Uuid;

/// Ajuste de saldo ligado a una deuda: `signed` positivo si entra dinero.
pub(crate) fn movement(
    user_id: Uuid,
    account_id: Uuid,
    signed: Decimal,
    currency: Currency,
    date: NaiveDate,
    contact_id: Option<Uuid>,
    description: String,
) -> Transaction {
    Transaction {
        meta: meta(None, user_id),
        kind: TransactionKind::Adjustment,
        status: TransactionStatus::Confirmed,
        amount: signed,
        currency,
        occurred_on: date,
        account_id: Some(account_id),
        to_account_id: None,
        account_amount: None,
        to_amount: None,
        base_amount: None,
        base_currency: None,
        category_id: None,
        tag_ids: Vec::new(),
        contact_id,
        recurring_rule_id: None,
        occurrence_date: None,
        description: Some(description),
        note: None,
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContactForm {
    pub name: String,
    pub phone: String,
    pub note: String,
    pub original: Option<Contact>,
}

impl ContactForm {
    pub fn edit(contact: &Contact) -> Self {
        Self {
            name: contact.name.clone(),
            phone: contact.phone.clone().unwrap_or_default(),
            note: contact.note.clone().unwrap_or_default(),
            original: Some(contact.clone()),
        }
    }

    pub fn validate(&self, user_id: Uuid) -> Result<Contact, FormError> {
        Ok(Contact {
            meta: self
                .original
                .as_ref()
                .map_or_else(|| meta(None, user_id), |original| original.meta.clone()),
            name: crate::forms::required_name(&self.name)?,
            phone: optional_text(&self.phone),
            note: optional_text(&self.note),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DebtForm {
    pub direction: DebtDirection,
    pub contact_id: Option<Uuid>,
    /// Si no se elige contacto, se crea uno con este nombre.
    pub new_contact: String,
    pub principal: String,
    pub currency: String,
    pub interest_rate: String,
    pub started_on: NaiveDate,
    pub due_on: Option<NaiveDate>,
    /// Al crear: cuántas cuotas. Al editar, si no está vacío, rehace el plan:
    /// conserva lo pagado y reparte lo pendiente en esta cantidad de cuotas.
    pub installments: String,
    pub first_installment: NaiveDate,
    /// Solo al rehacer el plan: monto a repartir. Vacío usa lo pendiente.
    pub pending: String,
    /// Solo al crear: cuenta de la que sale o a la que entra el dinero.
    pub account_id: Option<Uuid>,
    pub description: String,
    pub closed: bool,
    pub original: Option<Debt>,
}

/// Lo que se guarda al crear o editar una deuda.
#[derive(Debug, Clone, PartialEq)]
pub struct DebtDraft {
    pub contact: Option<Contact>,
    pub debt: Debt,
    /// Cuotas nuevas o modificadas.
    pub installments: Vec<DebtInstallment>,
    /// Cuotas que se borran al rehacer el plan.
    pub removed_installments: Vec<Uuid>,
    pub movement: Option<Transaction>,
}

impl DebtForm {
    pub fn new(data: &Data, today: NaiveDate) -> Self {
        Self {
            direction: DebtDirection::OwedToMe,
            contact_id: None,
            new_contact: String::new(),
            principal: String::new(),
            currency: crate::views::base_currency(data).to_string(),
            interest_rate: String::new(),
            started_on: today,
            due_on: None,
            installments: String::new(),
            first_installment: today.checked_add_months(Months::new(1)).unwrap_or(today),
            pending: String::new(),
            account_id: None,
            description: String::new(),
            closed: false,
            original: None,
        }
    }

    pub fn edit(debt: &Debt, today: NaiveDate, lang: Lang) -> Self {
        Self {
            direction: debt.direction,
            contact_id: debt.contact_id,
            new_contact: String::new(),
            principal: amount_for_input(debt.principal, lang),
            currency: debt.currency.to_string(),
            interest_rate: debt
                .interest_rate
                .map(|rate| amount_for_input(rate, lang))
                .unwrap_or_default(),
            started_on: debt.started_on.unwrap_or(today),
            due_on: debt.due_on,
            installments: String::new(),
            first_installment: today.checked_add_months(Months::new(1)).unwrap_or(today),
            pending: String::new(),
            account_id: None,
            description: debt.description.clone().unwrap_or_default(),
            closed: debt.closed,
            original: Some(debt.clone()),
        }
    }

    /// Lo pendiente que se repartiría al rehacer el plan, para mostrarlo como
    /// sugerencia. Se calcula a la fecha de la primera cuota nueva.
    pub fn pending_hint(&self, data: &Data, lang: Lang) -> Option<String> {
        let original = self.original.as_ref()?;
        let state = summary(data, original, self.first_installment).ok()?;
        Some(amount_for_input(state.outstanding, lang))
    }

    pub fn validate(&self, data: &Data, lang: Lang) -> Result<DebtDraft, FormError> {
        let user_id = data.user_id;
        let principal = amount(&self.principal, lang, false)?;
        let currency = currency(&self.currency)?;
        let interest_rate = optional_amount(&self.interest_rate, lang)?;
        if self.original.is_none() {
            check_account(data, self.account_id, &currency)?;
        }
        let contact = match (self.contact_id, optional_text(&self.new_contact)) {
            (None, Some(name)) => Some(Contact {
                meta: meta(None, user_id),
                name,
                phone: None,
                note: None,
            }),
            _ => None,
        };
        let contact_id = self
            .contact_id
            .or_else(|| contact.as_ref().map(|contact| contact.meta.id));
        let debt = Debt {
            meta: self
                .original
                .as_ref()
                .map_or_else(|| meta(None, user_id), |original| original.meta.clone()),
            contact_id,
            direction: self.direction,
            principal,
            currency: currency.clone(),
            interest_rate,
            started_on: Some(self.started_on),
            due_on: self.due_on,
            closed: self.closed,
            description: optional_text(&self.description),
        };

        let count: u32 = match self.installments.trim() {
            "" => 0,
            text => text
                .parse()
                .ok()
                .filter(|n| (1..=360).contains(n))
                .ok_or(FormError::AmountInvalid)?,
        };
        let new_installments = |total: Decimal| -> Vec<DebtInstallment> {
            split_installments(total, count, currency_decimals(&currency))
                .into_iter()
                .enumerate()
                .map(|(index, part)| DebtInstallment {
                    meta: meta(None, user_id),
                    debt_id: debt.meta.id,
                    due_on: self
                        .first_installment
                        .checked_add_months(Months::new(index as u32))
                        .unwrap_or(self.first_installment),
                    amount: part,
                    note: None,
                })
                .collect()
        };
        let mut removed_installments = Vec::new();
        let installments = match (&self.original, count) {
            (_, 0) => Vec::new(),
            (None, _) => new_installments(principal),
            (Some(original), _) => {
                let state = summary(data, original, self.first_installment)
                    .map_err(|_| FormError::AmountInvalid)?;
                let pending = if self.pending.trim().is_empty() {
                    state.outstanding
                } else {
                    amount(&self.pending, lang, false)?
                };
                if pending.is_zero() {
                    return Err(FormError::AmountRequired);
                }
                let change = replan(&state);
                // Los pagos cubren las cuotas por fecha: lo que se conserva debe
                // vencer antes de la primera cuota nueva, o los pagos ya hechos
                // pasarían a cubrir las nuevas.
                let limit = self
                    .first_installment
                    .pred_opt()
                    .unwrap_or(self.first_installment);
                let mut kept = Vec::new();
                for status in &state.installments {
                    if change.remove.contains(&status.id) {
                        continue;
                    }
                    let Some(item) = data
                        .installments
                        .iter()
                        .find(|item| item.meta.id == status.id)
                    else {
                        continue;
                    };
                    let amount = match change.shrink {
                        Some((id, paid)) if id == status.id => paid,
                        _ => item.amount,
                    };
                    let due_on = item.due_on.min(limit);
                    if amount != item.amount || due_on != item.due_on {
                        kept.push(DebtInstallment {
                            amount,
                            due_on,
                            ..item.clone()
                        });
                    }
                }
                if !change.paid_without_plan.is_zero() {
                    kept.push(DebtInstallment {
                        meta: meta(None, user_id),
                        debt_id: debt.meta.id,
                        due_on: original.started_on.unwrap_or(limit).min(limit),
                        amount: change.paid_without_plan,
                        note: None,
                    });
                }
                removed_installments = change.remove;
                kept.extend(new_installments(pending));
                kept
            }
        };

        let who = contact
            .as_ref()
            .map(|contact| contact.name.clone())
            .or_else(|| data.contact_name(contact_id).map(str::to_owned));
        let movement = match (self.original.is_none(), self.account_id) {
            (true, Some(account_id)) => {
                // Prestar saca dinero de la cuenta; pedir prestado lo trae.
                let signed = match self.direction {
                    DebtDirection::OwedToMe => -principal,
                    DebtDirection::IOwe => principal,
                };
                let label = texts(lang).lent_label;
                Some(movement(
                    user_id,
                    account_id,
                    signed,
                    currency,
                    self.started_on,
                    contact_id,
                    who.map_or_else(|| label.to_owned(), |who| format!("{label} · {who}")),
                ))
            }
            _ => None,
        };
        Ok(DebtDraft {
            contact,
            debt,
            installments,
            removed_installments,
            movement,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PaymentForm {
    pub debt: Debt,
    pub amount: String,
    pub date: NaiveDate,
    pub account_id: Option<Uuid>,
    pub note: String,
}

impl PaymentForm {
    /// Propone el monto de la próxima cuota o todo lo pendiente.
    pub fn new(data: &Data, debt: &Debt, today: NaiveDate, lang: Lang) -> Self {
        let suggested = summary(data, debt, today)
            .ok()
            .and_then(|summary| {
                summary
                    .next_due
                    .map(|(_, due)| due)
                    .or(Some(summary.outstanding))
            })
            .filter(|value| !value.is_zero())
            .map(|value| amount_for_input(value, lang))
            .unwrap_or_default();
        Self {
            debt: debt.clone(),
            amount: suggested,
            date: today,
            account_id: None,
            note: String::new(),
        }
    }

    pub fn validate(
        &self,
        data: &Data,
        lang: Lang,
    ) -> Result<(DebtPayment, Option<Transaction>), FormError> {
        let user_id = data.user_id;
        let value = amount(&self.amount, lang, false)?;
        check_account(data, self.account_id, &self.debt.currency)?;
        let movement = self.account_id.map(|account_id| {
            let signed = match self.debt.direction {
                DebtDirection::OwedToMe => value,
                DebtDirection::IOwe => -value,
            };
            let label = texts(lang).debt_payment_label;
            let who = data
                .contact_name(self.debt.contact_id)
                .map(str::to_owned)
                .or_else(|| self.debt.description.clone());
            movement(
                user_id,
                account_id,
                signed,
                self.debt.currency.clone(),
                self.date,
                self.debt.contact_id,
                who.map_or_else(|| label.to_owned(), |who| format!("{label} · {who}")),
            )
        });
        let payment = DebtPayment {
            meta: meta(None, user_id),
            debt_id: self.debt.meta.id,
            installment_id: None,
            transaction_id: movement.as_ref().map(|tx| tx.meta.id),
            amount: value,
            paid_on: self.date,
            note: optional_text(&self.note),
        };
        Ok((payment, movement))
    }
}

/// Cómo se reparte un gasto compartido.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SplitMode {
    #[default]
    Equal,
    /// Cada contacto pone un monto; mi parte es lo que sobra.
    Amounts,
    /// Cada contacto pone un porcentaje del total; mi parte es lo que sobra.
    Percent,
}

pub const SPLIT_MODES: [SplitMode; 3] = [SplitMode::Equal, SplitMode::Amounts, SplitMode::Percent];

impl SplitMode {
    pub fn label(self, lang: Lang) -> &'static str {
        let t = texts(lang);
        match self {
            SplitMode::Equal => t.split_equal,
            SplitMode::Amounts => t.split_amounts,
            SplitMode::Percent => t.split_percent,
        }
    }
}

/// Gasto pagado por mí y repartido entre contactos, en partes iguales o no.
#[derive(Debug, Clone, PartialEq)]
pub struct SharedExpenseForm {
    pub amount: String,
    pub currency: String,
    pub date: NaiveDate,
    pub account_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub description: String,
    pub contacts: Vec<Uuid>,
    pub include_me: bool,
    pub mode: SplitMode,
    /// Monto o porcentaje de cada contacto, según `mode`. Se ignora en partes iguales.
    pub shares: BTreeMap<Uuid, String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SharedDraft {
    /// Mi parte, como gasto normal del mes.
    pub expense: Option<Transaction>,
    /// Lo que adelanté por los demás: sale de la cuenta sin ser gasto propio.
    pub advance: Option<Transaction>,
    pub debts: Vec<Debt>,
}

impl SharedExpenseForm {
    pub fn new(data: &Data, today: NaiveDate) -> Self {
        let accounts = data.selectable_accounts(None);
        Self {
            amount: String::new(),
            currency: crate::views::base_currency(data).to_string(),
            date: today,
            account_id: (accounts.len() == 1).then(|| accounts[0].meta.id),
            category_id: None,
            description: String::new(),
            contacts: Vec::new(),
            include_me: true,
            mode: SplitMode::Equal,
            shares: BTreeMap::new(),
        }
    }

    /// Parte de cada contacto (en el orden de `contacts`) y la mía. Sin incluirme,
    /// las partes de los contactos suman exactamente el total.
    fn split(
        &self,
        total: Decimal,
        decimals: u32,
        lang: Lang,
    ) -> Result<(Vec<Decimal>, Decimal), FormError> {
        let count = self.contacts.len();
        if count == 0 {
            return Err(FormError::NameRequired);
        }
        let down = |value: Decimal| {
            value.round_dp_with_strategy(decimals, rust_decimal::RoundingStrategy::ToZero)
        };
        let typed = |id: &Uuid| -> Result<Decimal, FormError> {
            let text = self.shares.get(id).map_or("", String::as_str);
            if text.trim().is_empty() {
                Ok(Decimal::ZERO)
            } else {
                amount(text, lang, false)
            }
        };
        let mut parts: Vec<Decimal> = match self.mode {
            SplitMode::Equal => {
                let people = count as u32 + u32::from(self.include_me);
                vec![down(total / Decimal::from(people)); count]
            }
            SplitMode::Amounts => {
                let parts = self
                    .contacts
                    .iter()
                    .map(typed)
                    .collect::<Result<Vec<_>, _>>()?;
                if parts.iter().any(|part| part.scale() > decimals) {
                    return Err(FormError::TooManyDecimals);
                }
                parts
            }
            SplitMode::Percent => {
                let percents = self
                    .contacts
                    .iter()
                    .map(typed)
                    .collect::<Result<Vec<_>, _>>()?;
                let sum: Decimal = percents.iter().copied().sum();
                if sum > Decimal::ONE_HUNDRED || (!self.include_me && sum != Decimal::ONE_HUNDRED) {
                    return Err(FormError::SplitMismatch);
                }
                percents
                    .into_iter()
                    .map(|percent| down(total * percent / Decimal::ONE_HUNDRED))
                    .collect()
            }
        };
        let others: Decimal = parts.iter().copied().sum();
        if others > total {
            return Err(FormError::SplitMismatch);
        }
        let mut mine = total - others;
        if !self.include_me && !mine.is_zero() {
            // Montos escritos a mano deben sumar el total; en partes iguales y
            // porcentajes, lo que sobra es solo redondeo y va al último contacto.
            if self.mode == SplitMode::Amounts {
                return Err(FormError::SplitMismatch);
            }
            if let Some(last) = parts.last_mut() {
                *last += mine;
            }
            mine = Decimal::ZERO;
        }
        Ok((parts, mine))
    }

    /// Montos calculados para mostrar mientras se llena el formulario: cada
    /// contacto y, al final, mi parte. Vacío si el reparto aún no es válido.
    pub fn preview(&self, data: &Data, lang: Lang) -> Vec<(String, String)> {
        let (Ok(total), Ok(currency)) =
            (amount(&self.amount, lang, false), currency(&self.currency))
        else {
            return Vec::new();
        };
        let Ok((parts, mine)) = self.split(total, currency_decimals(&currency), lang) else {
            return Vec::new();
        };
        let money = |value: Decimal| format_money(&Money::new(value, currency.clone()), lang);
        let mut lines: Vec<(String, String)> = self
            .contacts
            .iter()
            .zip(parts)
            .map(|(id, part)| {
                let name = data
                    .contact(*id)
                    .map(|c| c.name.clone())
                    .unwrap_or_default();
                (name, money(part))
            })
            .collect();
        if self.include_me {
            lines.push((texts(lang).my_share.to_owned(), money(mine)));
        }
        lines
    }

    pub fn validate(&self, data: &Data, lang: Lang) -> Result<SharedDraft, FormError> {
        let user_id = data.user_id;
        let total = amount(&self.amount, lang, false)?;
        let currency = currency(&self.currency)?;
        check_account(data, self.account_id, &currency)?;
        let (parts, mine) = self.split(total, currency_decimals(&currency), lang)?;
        let others: Decimal = parts.iter().copied().sum();
        let description = optional_text(&self.description);
        let expense = (self.include_me && !mine.is_zero()).then(|| Transaction {
            meta: meta(None, user_id),
            kind: TransactionKind::Expense,
            status: TransactionStatus::Confirmed,
            amount: mine,
            currency: currency.clone(),
            occurred_on: self.date,
            account_id: self.account_id,
            to_account_id: None,
            account_amount: None,
            to_amount: None,
            base_amount: None,
            base_currency: None,
            category_id: self.category_id,
            tag_ids: Vec::new(),
            contact_id: None,
            recurring_rule_id: None,
            occurrence_date: None,
            description: description.clone(),
            note: None,
        });
        let names: Vec<&str> = self
            .contacts
            .iter()
            .filter_map(|id| data.contact(*id).map(|contact| contact.name.as_str()))
            .collect();
        let advance = self.account_id.map(|account_id| {
            movement(
                user_id,
                account_id,
                -others,
                currency.clone(),
                self.date,
                None,
                format!("{}: {}", texts(lang).shared_label, names.join(", ")),
            )
        });
        let debts = self
            .contacts
            .iter()
            .zip(parts)
            .filter(|(_, part)| !part.is_zero())
            .map(|(contact_id, part)| Debt {
                meta: meta(None, user_id),
                contact_id: Some(*contact_id),
                direction: DebtDirection::OwedToMe,
                principal: part,
                currency: currency.clone(),
                interest_rate: None,
                started_on: Some(self.date),
                due_on: None,
                closed: false,
                description: description.clone(),
            })
            .collect();
        Ok(SharedDraft {
            expense,
            advance,
            debts,
        })
    }
}

pub fn summary(
    data: &Data,
    debt: &Debt,
    today: NaiveDate,
) -> Result<DebtSummary, caudal_core::MoneyError> {
    summarize_debt(debt, &data.installments, &data.payments, today)
}

#[derive(Debug, Clone, PartialEq)]
pub struct InstallmentView {
    pub due_text: String,
    pub amount_text: String,
    pub settled: bool,
    pub overdue: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DebtView {
    pub id: Uuid,
    pub title: String,
    pub direction: DebtDirection,
    pub direction_label: &'static str,
    pub outstanding_text: String,
    pub detail: String,
    /// Fracción pagada, de 0 a 1, para una barra de progreso.
    pub progress: f32,
    pub next_due_text: Option<String>,
    pub overdue: bool,
    pub settled: bool,
    pub tone: Tone,
    pub installments: Vec<InstallmentView>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContactView {
    pub id: Uuid,
    pub name: String,
    /// "Te debe 10.000 CLP · Le debes 5 USD".
    pub balance_text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DebtsView {
    pub owed_to_me: Vec<String>,
    pub i_owe: Vec<String>,
    pub contacts: Vec<ContactView>,
    pub open: Vec<DebtView>,
    pub settled: Vec<DebtView>,
}

pub fn debts_view(data: &Data, today: NaiveDate, lang: Lang) -> DebtsView {
    let t = texts(lang);
    let mut owed_to_me: BTreeMap<Currency, Decimal> = BTreeMap::new();
    let mut i_owe: BTreeMap<Currency, Decimal> = BTreeMap::new();
    let mut by_contact: BTreeMap<Uuid, BTreeMap<Currency, Decimal>> = BTreeMap::new();
    let mut open = Vec::new();
    let mut settled = Vec::new();

    for debt in &data.debts {
        let Ok(summary) = summary(data, debt, today) else {
            continue;
        };
        let money = |value: Decimal| format_money(&Money::new(value, debt.currency.clone()), lang);
        if !summary.settled {
            let (totals, signed) = match debt.direction {
                DebtDirection::OwedToMe => (&mut owed_to_me, summary.outstanding),
                DebtDirection::IOwe => (&mut i_owe, -summary.outstanding),
            };
            *totals.entry(debt.currency.clone()).or_default() += summary.outstanding;
            if let Some(contact) = debt.contact_id {
                *by_contact
                    .entry(contact)
                    .or_default()
                    .entry(debt.currency.clone())
                    .or_default() += signed;
            }
        }
        let who = data.contact_name(debt.contact_id);
        let title = match (who, &debt.description) {
            (Some(who), Some(what)) => format!("{who} · {what}"),
            (Some(who), None) => who.to_owned(),
            (None, Some(what)) => what.clone(),
            (None, None) => t.direction(debt.direction).to_owned(),
        };
        let progress = if summary.total.is_zero() {
            1.0
        } else {
            (summary.paid / summary.total)
                .min(Decimal::ONE)
                .to_string()
                .parse()
                .unwrap_or(0.0)
        };
        let view = DebtView {
            id: debt.meta.id,
            title,
            direction: debt.direction,
            direction_label: t.direction(debt.direction),
            outstanding_text: money(summary.outstanding),
            detail: format!(
                "{} {} · {} {}",
                t.paid,
                money(summary.paid),
                t.total,
                money(summary.total)
            ),
            progress,
            next_due_text: summary.next_due.map(|(date, value)| {
                format!("{} {} · {}", t.next, format_date(date, lang), money(value))
            }),
            overdue: summary.overdue,
            settled: summary.settled,
            tone: match debt.direction {
                DebtDirection::OwedToMe => Tone::Positive,
                DebtDirection::IOwe => Tone::Negative,
            },
            installments: summary
                .installments
                .iter()
                .map(|item| InstallmentView {
                    due_text: format_date(item.due_on, lang),
                    amount_text: money(item.amount),
                    settled: item.settled,
                    overdue: item.overdue,
                })
                .collect(),
        };
        if view.settled {
            settled.push(view);
        } else {
            open.push(view);
        }
    }
    open.sort_by_key(|view| (!view.overdue, view.title.to_lowercase()));

    let totals = |map: BTreeMap<Currency, Decimal>| {
        map.into_iter()
            .filter(|(_, value)| !value.is_zero())
            .map(|(currency, value)| format_money(&Money::new(value, currency), lang))
            .collect::<Vec<_>>()
    };
    let contacts = data
        .contacts
        .iter()
        .map(|contact| {
            let balances = by_contact
                .get(&contact.meta.id)
                .cloned()
                .unwrap_or_default();
            let parts: Vec<String> = balances
                .iter()
                .filter(|(_, value)| !value.is_zero())
                .map(|(currency, value)| {
                    let label = if value.is_sign_positive() {
                        t.they_owe_you
                    } else {
                        t.you_owe
                    };
                    format!(
                        "{label} {}",
                        format_money(&Money::new(value.abs(), currency.clone()), lang)
                    )
                })
                .collect();
            let net: Decimal = balances.values().copied().sum();
            ContactView {
                id: contact.meta.id,
                name: contact.name.clone(),
                balance_text: if parts.is_empty() {
                    t.settled.to_owned()
                } else {
                    parts.join(" · ")
                },
                tone: if net.is_zero() {
                    Tone::Neutral
                } else if net.is_sign_positive() {
                    Tone::Positive
                } else {
                    Tone::Negative
                },
            }
        })
        .collect();

    DebtsView {
        owed_to_me: totals(owed_to_me),
        i_owe: totals(i_owe),
        contacts,
        open,
        settled,
    }
}

/// El dinero de una deuda o gasto compartido solo se mueve en cuentas de su moneda.
fn check_account(
    data: &Data,
    account_id: Option<Uuid>,
    currency: &Currency,
) -> Result<(), FormError> {
    match account_id.and_then(|id| data.account(id)) {
        Some(account) if &account.currency != currency => Err(FormError::AccountCurrencyMismatch),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::AccountForm;
    use caudal_core::ledger::account_balances;
    use std::str::FromStr;

    const USER: Uuid = Uuid::from_u128(1);

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 11, 9).unwrap()
    }

    fn day(value: &str) -> NaiveDate {
        value.parse().unwrap()
    }

    fn data_with_account() -> Data {
        let mut data = Data {
            user_id: USER,
            ..Data::default()
        };
        let account = AccountForm {
            name: "Banco".into(),
            currency: "CLP".into(),
            opening_balance: "500000".into(),
            ..AccountForm::new(&data)
        }
        .validate(USER, Lang::Es)
        .unwrap();
        data.accounts.push(account);
        data
    }

    fn balance(data: &Data) -> Decimal {
        account_balances(&data.accounts, &data.transactions).unwrap()[&data.accounts[0].meta.id]
            .balance
            .amount
    }

    #[test]
    fn prestamo_en_cuotas_y_pago_parcial_mueven_cuenta_y_deuda() {
        let mut data = data_with_account();
        let account = data.accounts[0].meta.id;
        let form = DebtForm {
            new_contact: "Ana".into(),
            principal: "100.000".into(),
            currency: "CLP".into(),
            installments: "3".into(),
            account_id: Some(account),
            ..DebtForm::new(&data, today())
        };
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert_eq!(draft.contact.as_ref().unwrap().name, "Ana");
        let amounts: Vec<_> = draft.installments.iter().map(|i| i.amount).collect();
        assert_eq!(
            amounts,
            vec![
                Decimal::from(33333),
                Decimal::from(33333),
                Decimal::from(33334)
            ]
        );
        data.contacts.push(draft.contact.clone().unwrap());
        data.debts.push(draft.debt.clone());
        data.installments.extend(draft.installments.clone());
        data.transactions.push(draft.movement.clone().unwrap());
        assert_eq!(balance(&data), Decimal::from(400_000));

        let mut payment = PaymentForm::new(&data, &draft.debt, today(), Lang::Es);
        assert_eq!(payment.amount, "33333");
        payment.amount = "20000".into();
        payment.account_id = Some(account);
        let (paid, tx) = payment.validate(&data, Lang::Es).unwrap();
        assert_eq!(paid.transaction_id, tx.as_ref().map(|tx| tx.meta.id));
        data.payments.push(paid);
        data.transactions.push(tx.unwrap());
        assert_eq!(balance(&data), Decimal::from(420_000));

        let view = debts_view(&data, today(), Lang::Es);
        assert_eq!(view.owed_to_me, vec!["80.000 CLP"]);
        assert_eq!(view.contacts[0].balance_text, "Te debe 80.000 CLP");
        assert_eq!(view.open[0].outstanding_text, "80.000 CLP");
        assert!(!view.open[0].installments[0].settled);

        // El préstamo y su devolución no son ingresos ni gastos del mes.
        let month = crate::views::dashboard(&data, today(), Lang::Es).month;
        assert_eq!(month.income, "0,00 USD");
    }

    #[test]
    fn rehacer_plan_de_cuotas_conserva_lo_pagado() {
        let mut data = data_with_account();
        let draft = DebtForm {
            new_contact: "Ana".into(),
            principal: "90.000".into(),
            currency: "CLP".into(),
            installments: "3".into(),
            ..DebtForm::new(&data, today())
        }
        .validate(&data, Lang::Es)
        .unwrap();
        data.debts.push(draft.debt.clone());
        data.installments.extend(draft.installments.clone());
        let mut payment = PaymentForm::new(&data, &draft.debt, today(), Lang::Es);
        payment.amount = "40000".into();
        data.payments
            .push(payment.validate(&data, Lang::Es).unwrap().0);

        let mut form = DebtForm::edit(&draft.debt, today(), Lang::Es);
        assert_eq!(form.pending_hint(&data, Lang::Es).as_deref(), Some("50000"));
        form.installments = "2".into();
        let replanned = form.validate(&data, Lang::Es).unwrap();
        // La primera cuota estaba pagada; la segunda, solo en 10.000; la tercera, nada.
        assert_eq!(
            replanned.removed_installments,
            vec![draft.installments[2].meta.id]
        );
        let amounts: Vec<_> = replanned.installments.iter().map(|i| i.amount).collect();
        assert_eq!(
            amounts,
            vec![
                Decimal::from(30_000),
                Decimal::from(10_000),
                Decimal::from(25_000),
                Decimal::from(25_000)
            ]
        );
        // Las cuotas conservadas vencían el 09/12 y el 09/01: pasan al día anterior a
        // la primera cuota nueva (09/12), para que los pagos sigan cubriéndolas.
        let dates: Vec<_> = replanned.installments.iter().map(|i| i.due_on).collect();
        assert_eq!(
            dates,
            vec![
                day("2026-12-08"),
                day("2026-12-08"),
                day("2026-12-09"),
                day("2027-01-09")
            ]
        );
        assert_eq!(
            replanned.installments[0].meta.id,
            draft.installments[0].meta.id
        );
        assert_eq!(
            replanned.installments[1].meta.id,
            draft.installments[1].meta.id
        );

        for item in replanned.installments {
            data.installments.retain(|old| old.meta.id != item.meta.id);
            data.installments.push(item);
        }
        data.installments
            .retain(|item| !replanned.removed_installments.contains(&item.meta.id));
        let state = summary(&data, &draft.debt, today()).unwrap();
        assert_eq!(state.total, Decimal::from(90_000));
        assert_eq!(state.outstanding, Decimal::from(50_000));
        assert_eq!(state.installments.iter().filter(|i| i.settled).count(), 2);

        // Se puede repartir otro monto (por ejemplo, con intereses pactados).
        let mut form = DebtForm::edit(&draft.debt, today(), Lang::Es);
        form.installments = "1".into();
        form.pending = "60.000".into();
        let last = form.validate(&data, Lang::Es).unwrap();
        assert_eq!(
            last.installments.last().unwrap().amount,
            Decimal::from(60_000)
        );
        form.pending = "0".into();
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::AmountRequired)
        );
    }

    #[test]
    fn rehacer_plan_de_deuda_sin_cuotas() {
        let mut data = data_with_account();
        let draft = DebtForm {
            direction: DebtDirection::IOwe,
            principal: "1000".into(),
            currency: "USD".into(),
            ..DebtForm::new(&data, today())
        }
        .validate(&data, Lang::Es)
        .unwrap();
        data.debts.push(draft.debt.clone());
        let mut payment = PaymentForm::new(&data, &draft.debt, today(), Lang::Es);
        payment.amount = "400".into();
        data.payments
            .push(payment.validate(&data, Lang::Es).unwrap().0);

        let mut form = DebtForm::edit(&draft.debt, today(), Lang::Es);
        form.installments = "3".into();
        let replanned = form.validate(&data, Lang::Es).unwrap();
        data.installments.extend(replanned.installments);
        let state = summary(&data, &draft.debt, today()).unwrap();
        assert_eq!(state.outstanding, Decimal::from(600));
        assert_eq!(state.installments.len(), 4);
        assert!(state.installments[0].settled);
        assert_eq!(state.next_due.unwrap().1, Decimal::from(200));
    }

    #[test]
    fn deuda_propia_sin_cuenta_ni_contacto() {
        let data = data_with_account();
        let form = DebtForm {
            direction: DebtDirection::IOwe,
            principal: "50".into(),
            currency: "USD".into(),
            description: "Tarjeta".into(),
            ..DebtForm::new(&data, today())
        };
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert!(
            draft.contact.is_none() && draft.movement.is_none() && draft.installments.is_empty()
        );
        let mut data = data;
        data.debts.push(draft.debt);
        let view = debts_view(&data, today(), Lang::Es);
        assert_eq!(view.i_owe, vec!["50,00 USD"]);
        assert_eq!(view.open[0].title, "Tarjeta");
    }

    #[test]
    fn gasto_compartido_reparte_y_crea_deudas() {
        let mut data = data_with_account();
        let account = data.accounts[0].meta.id;
        for name in ["Ana", "Luis"] {
            data.contacts.push(
                ContactForm {
                    name: name.into(),
                    ..ContactForm::default()
                }
                .validate(USER)
                .unwrap(),
            );
        }
        let form = SharedExpenseForm {
            amount: "30.001".into(),
            currency: "CLP".into(),
            account_id: Some(account),
            description: "Asado".into(),
            contacts: data.contacts.iter().map(|c| c.meta.id).collect(),
            ..SharedExpenseForm::new(&data, today())
        };
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert_eq!(draft.debts.len(), 2);
        assert!(
            draft
                .debts
                .iter()
                .all(|d| d.principal == Decimal::from(10000))
        );
        let expense = draft.expense.clone().unwrap();
        assert_eq!(expense.amount, Decimal::from(10001));
        let advance = draft.advance.clone().unwrap();
        assert_eq!(advance.amount, Decimal::from(-20000));
        data.transactions.extend([expense, advance]);
        // La cuenta baja el total; el gasto del mes es solo mi parte.
        assert_eq!(balance(&data), Decimal::from(469_999));
        data.debts.extend(draft.debts);
        let view = debts_view(&data, today(), Lang::Es);
        assert_eq!(view.owed_to_me, vec!["20.000 CLP"]);

        let empty = SharedExpenseForm {
            contacts: Vec::new(),
            ..form
        };
        assert!(empty.validate(&data, Lang::Es).is_err());
    }

    fn shared_with_two(data: &mut Data) -> SharedExpenseForm {
        for name in ["Ana", "Luis"] {
            data.contacts.push(
                ContactForm {
                    name: name.into(),
                    ..ContactForm::default()
                }
                .validate(USER)
                .unwrap(),
            );
        }
        SharedExpenseForm {
            amount: "100".into(),
            currency: "USD".into(),
            // La cuenta de ejemplo es en CLP: estos gastos no la mueven.
            account_id: None,
            contacts: data.contacts.iter().map(|c| c.meta.id).collect(),
            ..SharedExpenseForm::new(data, today())
        }
    }

    fn principals(draft: &SharedDraft) -> Vec<Decimal> {
        draft.debts.iter().map(|debt| debt.principal).collect()
    }

    fn dec(value: &str) -> Decimal {
        Decimal::from_str(value).unwrap()
    }

    #[test]
    fn reparto_por_montos() {
        let mut data = data_with_account();
        let mut form = shared_with_two(&mut data);
        let (ana, luis) = (form.contacts[0], form.contacts[1]);
        form.mode = SplitMode::Amounts;
        form.shares = BTreeMap::from([(ana, "30".into()), (luis, "20,5".into())]);
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert_eq!(principals(&draft), vec![dec("30"), dec("20.5")]);
        assert_eq!(draft.expense.unwrap().amount, dec("49.5"));
        assert_eq!(
            form.preview(&data, Lang::Es),
            vec![
                ("Ana".to_owned(), "30,00 USD".to_owned()),
                ("Luis".to_owned(), "20,50 USD".to_owned()),
                ("Mi parte".to_owned(), "49,50 USD".to_owned()),
            ]
        );

        // Un contacto sin monto no queda debiendo nada.
        form.shares.insert(luis, String::new());
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert_eq!(principals(&draft), vec![dec("30")]);

        // Más que el total, o sin incluirme y sin sumar el total: no cuadra.
        form.shares.insert(luis, "80".into());
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::SplitMismatch)
        );
        assert!(form.preview(&data, Lang::Es).is_empty());
        form.shares.insert(luis, "50".into());
        form.include_me = false;
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::SplitMismatch)
        );
        form.shares.insert(luis, "70".into());
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert!(draft.expense.is_none());
        assert_eq!(principals(&draft), vec![dec("30"), dec("70")]);

        form.shares.insert(luis, "1,234".into());
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::TooManyDecimals)
        );
    }

    #[test]
    fn reparto_por_porcentajes() {
        let mut data = data_with_account();
        let mut form = shared_with_two(&mut data);
        let (ana, luis) = (form.contacts[0], form.contacts[1]);
        form.mode = SplitMode::Percent;
        form.amount = "10".into();
        form.shares = BTreeMap::from([(ana, "33,333".into()), (luis, "25".into())]);
        let draft = form.validate(&data, Lang::Es).unwrap();
        // Se redondea hacia abajo y lo que sobra queda en mi parte.
        assert_eq!(principals(&draft), vec![dec("3.33"), dec("2.5")]);
        assert_eq!(draft.expense.unwrap().amount, dec("4.17"));

        form.shares.insert(luis, "70".into());
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::SplitMismatch)
        );

        // Sin incluirme deben sumar 100 %, y el redondeo va al último.
        form.include_me = false;
        form.shares = BTreeMap::from([(ana, "33,33".into()), (luis, "66,67".into())]);
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert_eq!(principals(&draft), vec![dec("3.33"), dec("6.67")]);
        assert_eq!(draft.advance, None);
        form.shares.insert(luis, "60".into());
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::SplitMismatch)
        );
    }

    #[test]
    fn partes_iguales_sin_mi_no_pierden_el_redondeo() {
        let mut data = data_with_account();
        let mut form = shared_with_two(&mut data);
        form.amount = "100,01".into();
        form.include_me = false;
        let draft = form.validate(&data, Lang::Es).unwrap();
        assert_eq!(principals(&draft), vec![dec("50"), dec("50.01")]);
    }

    #[test]
    fn cuotas_invalidas() {
        let data = data_with_account();
        let form = DebtForm {
            principal: "10".into(),
            installments: "0".into(),
            ..DebtForm::new(&data, today())
        };
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::AmountInvalid)
        );
        let _ = Decimal::from_str("1");
    }
}

#[cfg(test)]
mod currency_tests {
    use super::*;
    use crate::forms::AccountForm;

    #[test]
    fn rechaza_cuenta_de_otra_moneda() {
        let user = Uuid::from_u128(1);
        let today = NaiveDate::from_ymd_opt(2026, 11, 9).unwrap();
        let mut data = Data {
            user_id: user,
            ..Data::default()
        };
        let usd = AccountForm {
            name: "USD".into(),
            currency: "USD".into(),
            ..AccountForm::new(&data)
        }
        .validate(user, Lang::Es)
        .unwrap();
        data.accounts.push(usd.clone());
        let form = DebtForm {
            principal: "1000".into(),
            currency: "CLP".into(),
            account_id: Some(usd.meta.id),
            ..DebtForm::new(&data, today)
        };
        assert_eq!(
            form.validate(&data, Lang::Es),
            Err(FormError::AccountCurrencyMismatch)
        );
        let draft = DebtForm {
            account_id: None,
            ..form
        }
        .validate(&data, Lang::Es)
        .unwrap();
        let payment = PaymentForm {
            account_id: Some(usd.meta.id),
            amount: "10".into(),
            ..PaymentForm::new(&data, &draft.debt, today, Lang::Es)
        };
        assert_eq!(
            payment.validate(&data, Lang::Es),
            Err(FormError::AccountCurrencyMismatch)
        );
    }
}
