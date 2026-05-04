use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::member::MemberId;

pub type ExpenseId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ExpenseType {
    Base,
    Food,
    Transport,
    Hobby,
    Savings,
    Investment,
    Utilitary,
    Medical,
    Secure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseCategory {
    pub id: ExpenseId,
    pub name: String,
    pub expense_type: ExpenseType,
    pub is_global: bool,
    pub icon: Option<String>,
    pub sort_order: i32,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseRecord {
    pub id: ExpenseId,
    pub category_id: ExpenseId,
    pub member_id: Option<MemberId>,
    pub amount: f64,
    pub currency: String,
    pub description: String,
    pub recorded_at: NaiveDate,
    pub is_recurring: bool,
    pub recurring_period: Option<RecurringPeriod>,
    pub bill_image_path: Option<String>,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecurringPeriod {
    Monthly,
    Weekly,
    Yearly,
    Biweekly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonthlyBudget {
    pub id: ExpenseId,
    pub category_id: ExpenseId,
    pub member_id: Option<MemberId>,
    pub year: i32,
    pub month: u32,
    pub planned_amount: f64,
    pub actual_amount: f64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationSuggestion {
    pub id: ExpenseId,
    pub category_id: ExpenseId,
    pub suggestion_type: SuggestionType,
    pub current_amount: f64,
    pub suggested_amount: f64,
    pub rationale: String,
    pub impact: String,
    pub is_applied: bool,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionType {
    Reduce,
    Eliminate,
    Negotiate,
    Substitute,
    Reallocate,
}
