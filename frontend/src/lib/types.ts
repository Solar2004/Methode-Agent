export type MemberRole = "admin" | "parent" | "child" | "teen"

export interface MemberProfile {
  id: string
  name: string
  role: MemberRole
  avatar_url?: string
  age?: number
  created_at: string
}

export interface Expense {
  id: string
  category_id: string
  category_name: string
  amount: number
  description: string
  date: string
  member_id?: string
  bill_image_path?: string
  is_recurring: boolean
  recurring_period?: string
  created_at: string
}

export interface ExpenseCategory {
  id: string
  name: string
  expense_type: string
  is_global: boolean
  icon?: string
  sort_order: number
}

export interface HealthMetrics {
  id: string
  member_id: string
  recorded_at: string
  weight_kg?: number
  height_cm?: number
  bmi?: number
  sleep_hours?: number
  sleep_quality?: string
  activity_minutes?: number
  activity_type?: string
  water_ml?: number
  notes?: string
  created_at: string
}

export interface SicknessReport {
  id: string
  member_id: string
  symptoms: string
  severity: "mild" | "moderate" | "severe"
  started_at: string
  ended_at?: string
  notes?: string
  is_resolved: boolean
  created_at: string
}

export interface FoodCategory {
  id: string
  name: string
  description?: string
  sort_order: number
}

export interface FoodItem {
  id: string
  category_id: string
  category_name: string
  name: string
  serving_size: string
  calories?: number
  protein_g?: number
  carbs_g?: number
  fat_g?: number
  fiber_g?: number
  is_active: boolean
}

export interface FoodLogEntry {
  id: string
  member_id: string
  food_item_id: string
  food_name: string
  meal: string
  serving_count: number
  logged_at: string
  created_at: string
}

export interface DietConfig {
  categories: DietCategoryConfig[]
  fasting: FastingConfig
}

export interface DietCategoryConfig {
  category: string
  allowed: boolean
  daily_grams?: number
  notes?: string
}

export interface FastingConfig {
  enabled: boolean
  meals_per_day: number
  fasting_hours: number
}

export type ObjectiveStatus = "active" | "completed" | "paused"

export interface Objective {
  id: string
  member_id: string
  title: string
  description?: string
  category: string
  priority: number
  target_date?: string
  status: ObjectiveStatus
  progress_pct: number
  created_at: string
}

export interface ScheduledBlock {
  id: string
  member_id: string
  objective_id: string
  date: string
  start_time?: string
  duration_minutes: number
  activity: string
  resource_url?: string
  is_completed: boolean
  created_by_agent: boolean
  created_at: string
}

export interface StudyPlan {
  id: string
  member_id: string
  subject: string
  goal: string
  duration_weeks: number
  progress: number
  created_at: string
}

export interface Lesson {
  id: string
  plan_id: string
  title: string
  content: string
  order: number
  delivered: boolean
}

export interface SkillManifest {
  id: string
  name: string
  version: string
  description: string
  load_level: string
  requires_confirmation: boolean
  triggers: string[]
  permissions: string[]
  is_enabled: boolean
}

export interface SkillState {
  skill_id: string
  member_id?: string
  is_enabled: boolean
  config?: Record<string, unknown>
  last_triggered?: string
  trigger_count: number
}

export interface Notification {
  id: string
  member_id?: string
  title: string
  body: string
  notification_type: "checkin" | "data_update" | "suggestion" | "alert"
  read: boolean
  created_at: string
}

export interface Suggestion {
  id: string
  category: string
  title: string
  description: string
  impact_estimate: string
  requires_confirmation: boolean
  applied: boolean
}
