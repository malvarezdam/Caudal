//! Presupuestos, metas de ahorro y simulador de pago de deudas.

use crate::charts::to_f64;
use crate::data::Data;
use crate::debts::summary;
use crate::format::{amount_for_input, format_date, format_money};
use crate::forms::{FormError, amount, currency, meta, optional_text, required_name};
use crate::i18n::{Lang, texts};
use crate::views::{Tone, base_currency};
use caudal_core::budgets::{budget_status, goal_status};
use caudal_core::debts::simulate_payoff;
use caudal_core::fx::FxTable;
use caudal_core::ledger::account_balances;
use caudal_core::model::{Budget, BudgetPeriod, Debt, DebtDirection, Goal, GoalContribution};
use caudal_core::money::{Currency, Money};
use chrono::{Datelike, Months, NaiveDate};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct BudgetForm {
    pub category_id: Option<Uuid>,
    pub amount: String,
    pub currency: String,
    pub period: BudgetPeriod,
    pub rollover: bool,
    pub original: Option<Budget>,
}

impl BudgetForm {
    pub fn new(data: &Data) -> Self {
        Self {
            category_id: None,
            amount: String::new(),
            currency: base_currency(data).to_string(),
            period: BudgetPeriod::Monthly,
            rollover: false,
            original: None,
        }
    }

    pub fn edit(budget: &Budget, lang: Lang) -> Self {
        Self {
            category_id: budget.category_id,
            amount: amount_for_input(budget.amount, lang),
            currency: budget.currency.to_string(),
            period: budget.period,
            rollover: budget.rollover,
            original: Some(budget.clone()),
        }
    }

    /// Un presupuesto nuevo empieza a contar este mes; no arrastra el pasado.
    pub fn validate(&self, data: &Data, today: NaiveDate, lang: Lang) -> Result<Budget, FormError> {
        let starts_on = match &self.original {
            Some(original) => original.starts_on,
            None => today.with_day(1),
        };
        Ok(Budget {
            meta: self.original.as_ref().map_or_else(
                || meta(None, data.user_id),
                |original| original.meta.clone(),
            ),
            category_id: self.category_id,
            amount: amount(&self.amount, lang, false)?,
            currency: currency(&self.currency)?,
            period: self.period,
            starts_on,
            ends_on: self.original.as_ref().and_then(|original| original.ends_on),
            rollover: self.rollover,
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BudgetView {
    pub id: Uuid,
    pub title: String,
    pub period_label: &'static str,
    pub spent_text: String,
    pub limit_text: String,
    pub remaining_text: String,
    /// Gastado / límite, puede pasar de 1.
    pub ratio: f32,
    pub over: bool,
    pub carried_text: Option<String>,
    pub inactive: bool,
    pub has_unconverted: bool,
}

/// De más usado a menos usado, los inactivos al final.
pub fn budgets_view(data: &Data, today: NaiveDate, lang: Lang) -> Vec<BudgetView> {
    let t = texts(lang);
    let fx = FxTable::new(data.fx_rates.iter().cloned());
    let mut views: Vec<BudgetView> = data
        .budgets
        .iter()
        .filter_map(|budget| {
            let status = budget_status(
                budget,
                &data.categories,
                &data.transactions,
                &data.splits,
                &fx,
                today,
            )
            .ok()?;
            let money =
                |value: Decimal| format_money(&Money::new(value, budget.currency.clone()), lang);
            let ratio = if status.limit <= Decimal::ZERO {
                if status.spent > Decimal::ZERO {
                    2.0
                } else {
                    0.0
                }
            } else {
                to_f64(status.spent / status.limit) as f32
            };
            Some(BudgetView {
                id: budget.meta.id,
                title: budget
                    .category_id
                    .and_then(|id| data.category_path(id))
                    .unwrap_or_else(|| t.all_expenses.to_owned()),
                period_label: match budget.period {
                    BudgetPeriod::Monthly => {
                        t.frequency_unit(caudal_core::model::Frequency::Monthly)
                    }
                    BudgetPeriod::Yearly => t.frequency_unit(caudal_core::model::Frequency::Yearly),
                },
                spent_text: money(status.spent),
                limit_text: money(status.limit),
                remaining_text: money(status.remaining),
                ratio,
                over: status.remaining < Decimal::ZERO,
                carried_text: (!status.carried.is_zero())
                    .then(|| format!("{} {}", t.carried, money(status.carried))),
                inactive: status.inactive,
                has_unconverted: !status.unconverted.is_empty(),
            })
        })
        .collect();
    views.sort_by(|a, b| {
        a.inactive
            .cmp(&b.inactive)
            .then(b.ratio.total_cmp(&a.ratio))
    });
    views
}

#[derive(Debug, Clone, PartialEq)]
pub struct GoalForm {
    pub name: String,
    pub target_amount: String,
    pub currency: String,
    pub target_date: Option<NaiveDate>,
    pub account_id: Option<Uuid>,
    pub note: String,
    pub original: Option<Goal>,
}

impl GoalForm {
    pub fn new(data: &Data) -> Self {
        Self {
            name: String::new(),
            target_amount: String::new(),
            currency: base_currency(data).to_string(),
            target_date: None,
            account_id: None,
            note: String::new(),
            original: None,
        }
    }

    pub fn edit(goal: &Goal, lang: Lang) -> Self {
        Self {
            name: goal.name.clone(),
            target_amount: amount_for_input(goal.target_amount, lang),
            currency: goal.currency.to_string(),
            target_date: goal.target_date,
            account_id: goal.account_id,
            note: goal.note.clone().unwrap_or_default(),
            original: Some(goal.clone()),
        }
    }

    pub fn validate(&self, data: &Data, lang: Lang) -> Result<Goal, FormError> {
        let currency = currency(&self.currency)?;
        if let Some(account) = self.account_id.and_then(|id| data.account(id))
            && account.currency != currency
        {
            return Err(FormError::AccountCurrencyMismatch);
        }
        Ok(Goal {
            meta: self.original.as_ref().map_or_else(
                || meta(None, data.user_id),
                |original| original.meta.clone(),
            ),
            name: required_name(&self.name)?,
            target_amount: amount(&self.target_amount, lang, false)?,
            currency,
            target_date: self.target_date,
            account_id: self.account_id,
            note: optional_text(&self.note),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContributionForm {
    pub goal: Goal,
    pub amount: String,
    pub date: NaiveDate,
    pub note: String,
}

impl ContributionForm {
    pub fn new(goal: &Goal, today: NaiveDate) -> Self {
        Self {
            goal: goal.clone(),
            amount: String::new(),
            date: today,
            note: String::new(),
        }
    }

    /// Admite negativos: retirar dinero de la meta también es libre.
    pub fn validate(&self, data: &Data, lang: Lang) -> Result<GoalContribution, FormError> {
        Ok(GoalContribution {
            meta: meta(None, data.user_id),
            goal_id: self.goal.meta.id,
            transaction_id: None,
            amount: amount(&self.amount, lang, true)?,
            contributed_on: self.date,
            note: optional_text(&self.note),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct GoalView {
    pub id: Uuid,
    pub name: String,
    pub saved_text: String,
    pub target_text: String,
    pub ratio: f32,
    pub reached: bool,
    pub uses_account: bool,
    pub target_date_text: Option<String>,
    pub projection_text: Option<String>,
    pub needed_text: Option<String>,
}

pub fn goals_view(data: &Data, today: NaiveDate, lang: Lang) -> Vec<GoalView> {
    let t = texts(lang);
    let balances = account_balances(&data.accounts, &data.transactions).unwrap_or_default();
    data.goals
        .iter()
        .map(|goal| {
            let account_balance = goal
                .account_id
                .and_then(|id| balances.get(&id))
                .filter(|balance| balance.balance.currency == goal.currency)
                .map(|balance| balance.balance.amount);
            let status = goal_status(goal, &data.contributions, account_balance, today);
            let money =
                |value: Decimal| format_money(&Money::new(value, goal.currency.clone()), lang);
            GoalView {
                id: goal.meta.id,
                name: goal.name.clone(),
                saved_text: money(status.saved),
                target_text: money(goal.target_amount),
                ratio: if goal.target_amount.is_zero() {
                    1.0
                } else {
                    to_f64(status.saved / goal.target_amount).clamp(0.0, 1.0) as f32
                },
                reached: status.reached,
                uses_account: account_balance.is_some(),
                target_date_text: goal
                    .target_date
                    .map(|date| format!("{} {}", t.target_date, format_date(date, lang))),
                projection_text: status
                    .projected_date
                    .filter(|_| !status.reached)
                    .map(|date| format!("{} {}", t.projection, format_date(date, lang))),
                needed_text: status.needed_per_month.map(|value| {
                    let estimate = crate::format::format_estimate(
                        &Money::new(value, goal.currency.clone()),
                        lang,
                    );
                    format!("{}: {estimate}", t.needed_monthly)
                }),
            }
        })
        .collect()
}

/// Simula pagar `payment` cada mes la deuda con su saldo pendiente e interés.
pub fn simulate(
    data: &Data,
    debt: &Debt,
    payment: &str,
    today: NaiveDate,
    lang: Lang,
) -> Result<String, FormError> {
    let payment = amount(payment, lang, false)?;
    let outstanding = summary(data, debt, today)
        .map(|state| state.outstanding)
        .unwrap_or(debt.principal);
    Ok(payoff(outstanding, debt, payment, today, lang).text)
}

struct Payoff {
    text: String,
    finishes: bool,
    interest: Decimal,
    finish: Option<NaiveDate>,
}

fn payoff(
    outstanding: Decimal,
    debt: &Debt,
    payment: Decimal,
    today: NaiveDate,
    lang: Lang,
) -> Payoff {
    let t = texts(lang);
    let plan = simulate_payoff(outstanding, debt.interest_rate.unwrap_or_default(), payment);
    if !plan.finishes {
        return Payoff {
            text: t.payoff_never.to_owned(),
            finishes: false,
            interest: plan.total_interest,
            finish: None,
        };
    }
    let finish = today.checked_add_months(Months::new(plan.months));
    let text = t.payoff_result(
        plan.months,
        &finish
            .map(|date| month_year(date, lang))
            .unwrap_or_default(),
        &crate::format::format_estimate(
            &Money::new(plan.total_interest, debt.currency.clone()),
            lang,
        ),
    );
    Payoff {
        text,
        finishes: true,
        interest: plan.total_interest,
        finish,
    }
}

fn month_year(date: NaiveDate, lang: Lang) -> String {
    format!("{}/{}", texts(lang).month_short(date.month()), date.year())
}

#[derive(Debug, Clone, PartialEq)]
pub struct PayoffRow {
    pub debt_id: Uuid,
    pub title: String,
    pub outstanding_text: String,
    pub rate_text: String,
    /// Resultado con el pago escrito; vacío si aún no hay pago.
    pub result_text: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PayoffComparison {
    pub rows: Vec<PayoffRow>,
    /// Una línea por moneda: pago mensual total, interés total y cuándo termina todo.
    pub totals: Vec<String>,
}

/// Las deudas que debo, cada una con el pago mensual que escriba el usuario
/// (`payments`, por id de deuda). Solo calcula sus escenarios: no ordena ni
/// sugiere qué pagar primero.
pub fn compare_payoffs(
    data: &Data,
    payments: &BTreeMap<Uuid, String>,
    today: NaiveDate,
    lang: Lang,
) -> PayoffComparison {
    let t = texts(lang);
    let mut rows = Vec::new();
    // Por moneda: pago total, interés total y última fecha (None si alguna no termina).
    let mut totals: BTreeMap<Currency, (Decimal, Decimal, Option<NaiveDate>)> = BTreeMap::new();
    for debt in data
        .debts
        .iter()
        .filter(|debt| debt.direction == DebtDirection::IOwe)
    {
        let Ok(state) = summary(data, debt, today) else {
            continue;
        };
        if state.settled || state.outstanding.is_zero() {
            continue;
        }
        let title = data
            .contact_name(debt.contact_id)
            .map(str::to_owned)
            .or_else(|| debt.description.clone())
            .unwrap_or_else(|| t.direction(debt.direction).to_owned());
        let rate_text = match debt.interest_rate {
            Some(rate) if rate > Decimal::ZERO => format!("{} %", amount_for_input(rate, lang)),
            _ => t.no_interest.to_owned(),
        };
        let typed = payments.get(&debt.meta.id).map_or("", String::as_str);
        let (result_text, tone) = if typed.trim().is_empty() {
            (String::new(), Tone::Neutral)
        } else {
            match amount(typed, lang, false) {
                Ok(payment) if !payment.is_zero() => {
                    let result = payoff(state.outstanding, debt, payment, today, lang);
                    let entry = totals.entry(debt.currency.clone()).or_insert((
                        Decimal::ZERO,
                        Decimal::ZERO,
                        Some(today),
                    ));
                    entry.0 += payment;
                    entry.1 += result.interest;
                    entry.2 = match (entry.2, result.finish) {
                        (Some(a), Some(b)) => Some(a.max(b)),
                        _ => None,
                    };
                    let tone = if result.finishes {
                        Tone::Neutral
                    } else {
                        Tone::Negative
                    };
                    (result.text, tone)
                }
                Ok(_) => (t.amount_required.to_owned(), Tone::Negative),
                Err(error) => (error.message(t).to_owned(), Tone::Negative),
            }
        };
        rows.push(PayoffRow {
            debt_id: debt.meta.id,
            title,
            outstanding_text: format_money(
                &Money::new(state.outstanding, debt.currency.clone()),
                lang,
            ),
            rate_text,
            result_text,
            tone,
        });
    }
    let totals = totals
        .into_iter()
        .map(|(currency, (payment, interest, finish))| {
            // El pago lo escribe el usuario; el interés es una estimación. Si alguna
            // deuda no termina, su interés no tiene fin: solo se muestra el pago.
            let mut line = format!(
                "{}: {}",
                t.monthly_payment,
                format_money(&Money::new(payment, currency.clone()), lang)
            );
            if let Some(finish) = finish {
                line.push_str(&format!(
                    " · {}: {} · {}",
                    t.total_interest,
                    crate::format::format_estimate(&Money::new(interest, currency.clone()), lang),
                    month_year(finish, lang)
                ));
            }
            line
        })
        .collect();
    PayoffComparison { rows, totals }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forms::{CategoryForm, TransactionForm};

    const USER: Uuid = Uuid::from_u128(1);

    fn day(value: &str) -> NaiveDate {
        value.parse().unwrap()
    }

    #[test]
    fn presupuesto_excedido_y_orden() {
        let mut data = Data {
            user_id: USER,
            ..Data::default()
        };
        let food = CategoryForm {
            name: "Comida".into(),
            ..CategoryForm::new()
        }
        .validate(USER)
        .unwrap();
        data.categories.push(food.clone());
        let mut form = TransactionForm::new(&data, day("2026-11-05"));
        form.amount = "120".into();
        form.category_id = Some(food.meta.id);
        data.transactions
            .push(form.validate(&data, USER, Lang::Es).unwrap());

        let tight = BudgetForm {
            category_id: Some(food.meta.id),
            amount: "100".into(),
            ..BudgetForm::new(&data)
        }
        .validate(&data, day("2026-11-01"), Lang::Es)
        .unwrap();
        let wide = BudgetForm {
            amount: "1000".into(),
            ..BudgetForm::new(&data)
        }
        .validate(&data, day("2026-11-01"), Lang::Es)
        .unwrap();
        data.budgets = vec![wide, tight];
        let views = budgets_view(&data, day("2026-11-09"), Lang::Es);
        assert_eq!(views[0].title, "Comida");
        assert!(views[0].over);
        assert_eq!(views[0].remaining_text, "-20,00 USD");
        assert_eq!(views[1].title, "Todos los gastos");
        assert!(!views[1].over);
    }

    #[test]
    fn meta_con_aportes_y_simulador() {
        let mut data = Data {
            user_id: USER,
            ..Data::default()
        };
        let goal = GoalForm {
            name: "Viaje".into(),
            target_amount: "1000".into(),
            target_date: Some(day("2027-05-01")),
            ..GoalForm::new(&data)
        }
        .validate(&data, Lang::Es)
        .unwrap();
        data.goals.push(goal.clone());
        for (amount, date) in [
            ("100", "2026-09-20"),
            ("100", "2026-10-20"),
            ("100", "2026-11-05"),
        ] {
            let item = ContributionForm {
                amount: amount.into(),
                date: day(date),
                ..ContributionForm::new(&goal, day(date))
            };
            data.contributions
                .push(item.validate(&data, Lang::Es).unwrap());
        }
        let view = &goals_view(&data, day("2026-11-09"), Lang::Es)[0];
        assert_eq!(view.saved_text, "300,00 USD");
        assert!((view.ratio - 0.3).abs() < 0.001);
        assert_eq!(
            view.projection_text.as_deref(),
            Some("A este ritmo, la alcanzas el 09/06/2027")
        );
        assert!(view.needed_text.as_deref().unwrap().ends_with("116,67 USD"));

        let debt = crate::debts::DebtForm {
            principal: "1000".into(),
            interest_rate: "24".into(),
            ..crate::debts::DebtForm::new(&data, day("2026-11-09"))
        }
        .validate(&data, Lang::Es)
        .unwrap()
        .debt;
        let text = simulate(&data, &debt, "100", day("2026-11-09"), Lang::Es).unwrap();
        assert!(
            text.starts_with("Terminas en 12 meses (nov/2027)"),
            "{text}"
        );
        assert_eq!(
            simulate(&data, &debt, "10", day("2026-11-09"), Lang::Es).unwrap(),
            texts(Lang::Es).payoff_never
        );
    }

    #[test]
    fn comparar_deudas_con_pagos_del_usuario() {
        let mut data = Data {
            user_id: USER,
            ..Data::default()
        };
        let mine = |description: &str, principal: &str, rate: &str| {
            crate::debts::DebtForm {
                direction: DebtDirection::IOwe,
                description: description.into(),
                principal: principal.into(),
                currency: "USD".into(),
                interest_rate: rate.into(),
                ..crate::debts::DebtForm::new(&Data::default(), day("2026-11-09"))
            }
            .validate(&Data::default(), Lang::Es)
            .unwrap()
            .debt
        };
        let card = mine("Tarjeta", "1000", "24");
        let loan = mine("Crédito", "600", "");
        let owed = crate::debts::DebtForm {
            principal: "50".into(),
            ..crate::debts::DebtForm::new(&data, day("2026-11-09"))
        }
        .validate(&data, Lang::Es)
        .unwrap()
        .debt;
        data.debts = vec![card.clone(), loan.clone(), owed];

        let today = day("2026-11-09");
        let empty = compare_payoffs(&data, &BTreeMap::new(), today, Lang::Es);
        // Solo lo que debo, sin resultado mientras no haya pago.
        let titles: Vec<_> = empty.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, vec!["Tarjeta", "Crédito"]);
        assert_eq!(empty.rows[0].rate_text, "24 %");
        assert_eq!(empty.rows[1].rate_text, "Sin interés");
        assert!(empty.rows.iter().all(|row| row.result_text.is_empty()));
        assert!(empty.totals.is_empty());

        let payments = BTreeMap::from([
            (card.meta.id, "100".to_owned()),
            (loan.meta.id, "200".to_owned()),
        ]);
        let view = compare_payoffs(&data, &payments, today, Lang::Es);
        assert!(
            view.rows[0]
                .result_text
                .starts_with("Terminas en 12 meses (nov/2027)")
        );
        assert!(
            view.rows[1]
                .result_text
                .starts_with("Terminas en 3 meses (feb/2027)")
        );
        assert_eq!(view.totals.len(), 1);
        assert_eq!(
            view.totals[0],
            "Pago mensual: 300,00 USD · Interés total: 127,04 USD · nov/2027"
        );

        // Un pago que no cubre el interés se marca y el total muestra solo el pago.
        let payments = BTreeMap::from([(card.meta.id, "10".to_owned())]);
        let view = compare_payoffs(&data, &payments, today, Lang::Es);
        assert_eq!(view.rows[0].tone, Tone::Negative);
        assert_eq!(view.rows[0].result_text, texts(Lang::Es).payoff_never);
        assert_eq!(view.totals[0], "Pago mensual: 10,00 USD");

        let payments = BTreeMap::from([(card.meta.id, "abc".to_owned())]);
        let view = compare_payoffs(&data, &payments, today, Lang::Es);
        assert_eq!(view.rows[0].tone, Tone::Negative);
        assert!(view.totals.is_empty());
    }
}
