use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::member::MemberId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodCategory {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodItem {
    pub id: Uuid,
    pub category_id: Uuid,
    pub name: String,
    pub serving_size: String,
    pub calories: Option<f64>,
    pub protein_g: Option<f64>,
    pub carbs_g: Option<f64>,
    pub fat_g: Option<f64>,
    pub fiber_g: Option<f64>,
    pub vitamins: Option<String>,
    pub is_active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FamilyDietConfig {
    pub id: Uuid,
    pub is_active: bool,
    pub allows_fasting: bool,
    pub fasting_meals_per_day: Option<i32>,
    pub fasting_hours: Option<i32>,
    pub restrictions: Option<String>,
    pub custom_notes: Option<String>,
    pub proposed_by_agent: Option<String>,
    pub proposed_at: Option<DateTime<Utc>>,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberDietProfile {
    pub member_id: MemberId,
    pub config_id: Uuid,
    pub daily_calorie_target: Option<i32>,
    pub protein_target_g: Option<f64>,
    pub carb_target_g: Option<f64>,
    pub fat_target_g: Option<f64>,
    pub allergies: Option<String>,
    pub preferences: Option<String>,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodLogEntry {
    pub id: Uuid,
    pub member_id: MemberId,
    pub food_item_id: Uuid,
    pub meal: Meal,
    pub serving_count: f64,
    pub logged_at: NaiveDate,
    pub timestamps: crate::Timestamps,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Meal {
    Breakfast,
    Lunch,
    Dinner,
    Snack,
    FastingMeal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DietAnalysis {
    pub benefits: Vec<String>,
    pub risks: Vec<String>,
    pub deficiencies: Vec<String>,
    pub nutritional_breakdown: std::collections::HashMap<String, f64>,
    pub member_analysis: std::collections::HashMap<MemberId, MemberDietAnalysis>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemberDietAnalysis {
    pub calorie_intake_avg: f64,
    pub protein_intake_avg: f64,
    pub carb_intake_avg: f64,
    pub fat_intake_avg: f64,
    pub targets_met: bool,
    pub warnings: Vec<String>,
}
