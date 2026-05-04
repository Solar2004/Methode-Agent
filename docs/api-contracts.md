# API Contracts — Rust Backend ↔ Next.js Frontend

## Conventions

- **Base URL**: `/api/v1`
- **Auth**: Session cookie (HttpOnly, Secure, SameSite=Strict) set on login
- **Content-Type**: `application/json`
- **Errors**: Uniform `{ "error": { "code": "...", "message": "..." } }`
- **Agent prefix**: `/api/v1/agent` for agent-initiated endpoints
- **Family context**: All endpoints scoped to the authenticated member's family, unless admin

---

## 1. Auth

### POST /api/v1/auth/login
```
Body:   { "username": string, "pin": string }
OK:     200 { "member": MemberProfile, "session_token": string }
Errors: 401 { "error": { "code": "INVALID_CREDENTIALS", "message": "..." } }
Action: Sets HttpOnly session cookie on response
```

### POST /api/v1/auth/logout
```
OK: 200
Action: Clears session cookie
```

### GET /api/v1/auth/session
```
OK: 200 { "member": MemberProfile }
Errors: 401 { "error": { "code": "NO_SESSION", "message": "..." } }
```

### GET /api/v1/auth/members (list family members for login selection)
```
OK: 200 { "members": [{ "id": string, "name": string, "role": string }] }
```

---

## 2. Family Members

### GET /api/v1/members
```
OK: 200 { "members": MemberProfile[] }
```

### GET /api/v1/members/:id
```
OK: 200 { "member": MemberProfile }
```

### PUT /api/v1/members/:id
```
Body:   { "name"?, "role"?, "pin"?, "avatar_url"? }
OK:     200 { "member": MemberProfile }
```

---

## 3. Economy

### GET /api/v1/economy/expenses
```
Query:  ?category={base|food|transport|hobbies|savings|investments|utilitaries|medical|secures}
        &member_id=... &from=date &to=date &page=1 &limit=20
OK:     200 { "expenses": Expense[], "total": number, "page": number }
```

### POST /api/v1/economy/expenses
```
Body:   { "category": string, "amount": f64, "description": string,
          "date": string, "member_id"?: string, "bill_image_url"?: string }
OK:     201 { "expense": Expense }
```

### PUT /api/v1/economy/expenses/:id
```
Body:   { "category"?, "amount"?, "description"?, "date"? }
OK:     200 { "expense": Expense }
```

### DELETE /api/v1/economy/expenses/:id
```
OK: 204
```

### GET /api/v1/economy/summary
```
OK: 200 { "total_expenses": f64, "by_category": { [category]: f64 },
          "by_member": { [member_id]: f64 }, "savings_rate": f64,
          "optimization_suggestions": Suggestion[] }
```

### POST /api/v1/economy/scan-bill
```
Body:   multipart/form-data { "image": file }
OK:     200 { "parsed": { "amount": f64, "category": string, "date": string,
          "merchant": string, "confidence": f64 } }
```

---

## 4. Medical

### GET /api/v1/medical/members/:id/metrics
```
Query:  ?from=date&to=date&limit=100
OK:     200 { "metrics": HealthMetrics[] }
```

### POST /api/v1/medical/members/:id/metrics
```
Body:   { "weight_kg"?: f64, "height_cm"?: f64, "bmi"?: f64,
          "sleep_hours"?: f64, "sleep_quality"?: string,
          "activity_minutes"?: i32, "activity_type"?: string,
          "water_ml"?: i32, "notes"?: string, "recorded_at": string }
OK:     201 { "metric": HealthMetrics }
```

### GET /api/v1/medical/members/:id/sickness
```
Query:  ?from=date&to=date
OK:     200 { "reports": SicknessReport[] }
```

### POST /api/v1/medical/members/:id/sickness
```
Body:   { "symptoms": string, "severity": string, "notes": string }
OK:     201 { "report": SicknessReport }
```

### GET /api/v1/medical/members/:id/current
```
OK:     200 { "current": { "weight_kg": f64, "height_cm": f64, "bmi": f64,
          "sleep_hours": f64, "sleep_quality": string,
          "activity_minutes": i32, "activity_type": string, "water_ml": i32,
          "trends": { "weight": "up"|"down"|"stable", "sleep": "up"|"down"|"stable",
                      "activity": "up"|"down"|"stable" } } }
```

### POST /api/v1/agent/medical/checkin
```
Body:   { "member_id": string, "message": string, "suggestions"?: string[] }
OK:     200
Purpose:  Agent-initiated health check-in to push to frontend
```

---

## 5. Food / Diet

### GET /api/v1/diet/config
```
OK:     200 { "diet": { "categories": DietCategoryConfig[],
          "fasting": { "enabled": bool, "meals": number, "hours": number },
          "member_overrides": { [member_id]: PerMemberDiet } } }
```

### PUT /api/v1/diet/config
```
Body:   { "categories"?: DietCategoryUpdate[], "fasting"?: FastingConfig }
OK:     200 { "diet": DietConfig }
```

### GET /api/v1/diet/analysis
```
OK:     200 { "benefits": string[], "risks": string[],
          "deficiencies": string[], "nutritional_breakdown": { [nutrient]: f64 },
          "member_analysis": { [member_id]: MemberDietAnalysis } }
```

### POST /api/v1/diet/member/:id/override
```
Body:   { "restrictions"?: string[], "preferences"?: string[], "calorie_target"?: f64 }
OK:     200 { "override": PerMemberDiet }
```

### POST /api/v1/agent/diet/suggestion
```
Body:   { "suggestion": DietSuggestion }
OK:     200 { "needs_confirmation": bool, "applied": bool }
Purpose:  Agent proposes diet change, returns confirmation requirement
```

### PUT /api/v1/diet/suggestion/:id/confirm
```
Body:   { "confirmed": bool, "modified_params"?: DietCategoryUpdate[] }
OK:     200 { "diet": DietConfig }
```

### GET /api/v1/diet/food-categories
```
OK:     200 { "categories": FoodCategory[] }
```

### GET /api/v1/diet/food-items
```
Query:  ?category_id=...
OK:     200 { "items": FoodItem[] }
```

### GET /api/v1/diet/food-log
```
Query:  ?member_id=...&from=date&to=date
OK:     200 { "entries": FoodLogEntry[] }
```

### POST /api/v1/diet/food-log
```
Body:   { "member_id": string, "food_item_id": string, "meal": string,
          "serving_count": f64, "logged_at": string }
OK:     201 { "entry": FoodLogEntry }
```

### DELETE /api/v1/diet/food-log/:id
```
OK: 204
```

---

## 6. Objectives

### GET /api/v1/objectives
```
Query:  ?member_id=...&status={active|completed|paused}
OK:     200 { "objectives": Objective[] }
```

### POST /api/v1/objectives
```
Body:   { "member_id": string, "title": string, "description": string,
          "target_date"?: string, "category": string }
OK:     201 { "objective": Objective }
```

### PUT /api/v1/objectives/:id
```
Body:   { "title"?, "description"?, "status"?, "progress"?: f64 }
OK:     200 { "objective": Objective }
```

### DELETE /api/v1/objectives/:id
```
OK: 204
```

### GET /api/v1/objectives/:id/schedule
```
OK:     200 { "schedule": { "daily_tasks": Task[], "weekly_plan": WeeklyPlan,
          "next_milestone": string } }
```

### POST /api/v1/objectives/:id/schedule
```
Body:   { "member_id": string, "date": string, "start_time"?: string,
          "duration_minutes": i32, "activity": string, "resource_url"?: string }
OK:     201 { "block": ScheduledBlock }
```

### PUT /api/v1/schedule/:id
```
Body:   { "activity"?, "start_time"?, "duration_minutes"?, "is_completed"?: bool }
OK:     200 { "block": ScheduledBlock }
```

### DELETE /api/v1/schedule/:id
```
OK: 204
```

### POST /api/v1/agent/objectives/checkin
```
Body:   { "member_id": string, "objective_id": string,
          "progress_update": string, "new_schedule"?: DailyTask[] }
OK:     200
Purpose:  Agent updates objective progress proactively
```

---

## 7. Study

### GET /api/v1/study
```
Query:  ?member_id=...&subject=...
OK:     200 { "plans": StudyPlan[] }
```

### POST /api/v1/study/plan
```
Body:   { "member_id": string, "subject": string, "goal": string,
          "duration_weeks": number, "materials": string[] }
OK:     201 { "plan": StudyPlan }
```

### GET /api/v1/study/plan/:id/lessons
```
OK:     200 { "lessons": Lesson[] }
```

### POST /api/v1/agent/study/deliver
```
Body:   { "member_id": string, "lesson_id": string,
          "voice_message_url"?: string, "content": string }
OK:     200
Purpose:  Agent delivers study material via voice or text
```

---

## 8. Skills

### GET /api/v1/skills
```
OK:     200 { "skills": SkillManifest[] }
```

### POST /api/v1/agent/skill/create
```
Body:   { "name": string, "description": string, "body": string,
          "triggers"?: string[], "permissions"?: string[] }
OK:     201 { "skill": SkillManifest }
```

### GET /api/v1/skills/:id
```
OK:     200 { "skill": SkillManifest, "state": SkillState }
```

### PUT /api/v1/skills/:id/state
```
Body:   { "is_enabled"?: bool, "config"?: object }
OK:     200 { "state": SkillState }
```

---

## 9. Agent Communication (Frontend ← Agent)

### GET /api/v1/notifications
```
OK:     200 { "notifications": Notification[] }
```

### POST /api/v1/notifications/:id/read
```
OK: 200
```

### GET /api/v1/agent/status
```
OK:     200 { "online": bool, "last_active": string, "current_task": string | null }
```

### WebSocket: /api/v1/ws (optional, for live updates)
```
Event types:
- "checkin": agent initiating conversation
- "update": data changed (economy/medical/diet updated)
- "notification": new notification
- "suggestion": agent has a suggestion requiring confirmation
```

---

## Data Types

```rust
struct MemberProfile {
    id: String,
    name: String,
    role: MemberRole,
    avatar_url: Option<String>,
    age: Option<i32>,
    created_at: String,
}

struct Expense {
    id: String,
    category_id: String,     // references expense_categories.id
    category_name: String,   // resolved from categories table for display
    amount: f64,
    description: String,
    date: String,
    member_id: Option<String>,
    bill_image_path: Option<String>,
    is_recurring: bool,
    recurring_period: Option<String>,
    created_at: String,
}

struct ExpenseCategory {
    id: String,
    name: String,
    expense_type: String,    // base | food | transport | hobby | savings
                             // | investment | utilitary | medical | secure
    is_global: bool,
    icon: Option<String>,
    sort_order: i32,
}

struct HealthMetrics {
    id: String,
    member_id: String,
    recorded_at: String,     // date
    weight_kg: Option<f64>,
    height_cm: Option<f64>,
    bmi: Option<f64>,
    sleep_hours: Option<f64>,
    sleep_quality: Option<String>,  // poor | fair | good | excellent
    activity_minutes: Option<i32>,
    activity_type: Option<String>,
    water_ml: Option<i32>,
    notes: Option<String>,
    created_at: String,
}

struct SicknessReport {
    id: String,
    member_id: String,
    symptoms: String,
    severity: String,        // mild | moderate | severe
    started_at: String,
    ended_at: Option<String>,
    notes: Option<String>,
    is_resolved: bool,
    created_at: String,
}

struct FoodCategory {
    id: String,
    name: String,
    description: Option<String>,
    sort_order: i32,
}

struct FoodItem {
    id: String,
    category_id: String,
    category_name: String,
    name: String,
    serving_size: String,
    calories: Option<f64>,
    protein_g: Option<f64>,
    carbs_g: Option<f64>,
    fat_g: Option<f64>,
    fiber_g: Option<f64>,
    is_active: bool,
}

struct FoodLogEntry {
    id: String,
    member_id: String,
    food_item_id: String,
    food_name: String,       // resolved for display
    meal: String,            // breakfast | lunch | dinner | snack
    serving_count: f64,
    logged_at: String,       // date
    created_at: String,
}

struct DietConfig {
    categories: DietCategoryConfig[],
    fasting: FastingConfig,
}

struct DietCategoryConfig {
    category: String,        // from food_categories.name
    allowed: bool,
    daily_grams: Option<f64>,
    notes: Option<String>,
}

struct FastingConfig {
    enabled: bool,
    meals_per_day: i32,
    fasting_hours: i32,
}

struct Objective {
    id: String,
    member_id: String,
    title: String,
    description: Option<String>,
    category: String,        // language | fitness | finance | education
                             // | health | career | personal | custom
    priority: i32,           // 1-5
    target_date: Option<String>,
    status: ObjectiveStatus,
    progress_pct: f64,       // 0.0 - 100.0
    created_at: String,
}

struct ScheduledBlock {
    id: String,
    member_id: String,
    objective_id: String,
    date: String,
    start_time: Option<String>,
    duration_minutes: i32,
    activity: String,
    resource_url: Option<String>,
    is_completed: bool,
    created_by_agent: bool,
    created_at: String,
}

struct StudyPlan {
    id: String,
    member_id: String,
    subject: String,
    goal: String,
    duration_weeks: i32,
    progress: f64,
    created_at: String,
}

struct Lesson {
    id: String,
    plan_id: String,
    title: String,
    content: String,
    order: i32,
    delivered: bool,
}

struct SkillManifest {
    id: String,
    name: String,
    version: String,
    description: String,
    load_level: String,      // index | on_demand | always
    requires_confirmation: bool,
    triggers: String[],      // JSON array
    permissions: String[],   // JSON array
    is_enabled: bool,
}

struct SkillState {
    skill_id: String,
    member_id: Option<String>,
    is_enabled: bool,
    config: Option<object>,
    last_triggered: Option<String>,
    trigger_count: i64,
}

struct Notification {
    id: String,
    member_id: Option<String>,  // null = all family
    title: String,
    body: String,
    notification_type: NotificationType,
    read: bool,
    created_at: String,
}

struct Suggestion {
    id: String,
    category: String,
    title: String,
    description: String,
    impact_estimate: String,
    requires_confirmation: bool,
    applied: bool,
}

enum MemberRole { Admin, Parent, Child, Teen }
enum ObjectiveStatus { Active, Completed, Paused }
enum NotificationType { Checkin, DataUpdate, Suggestion, Alert }
```

---

## Auth Middleware Pattern

```
Request → Session Cookie → Validate (SQLite lookup) →
  │
  ├─ Valid: inject MemberContext → handler
  │
  └─ Invalid: 401

MemberContext { member_id: String, role: MemberRole }
```

---

## Error Codes

| Code | Meaning |
|------|---------|
| NO_SESSION | Not authenticated |
| INVALID_CREDENTIALS | Wrong username/pin |
| FORBIDDEN | No permission for resource |
| NOT_FOUND | Resource not found |
| VALIDATION_ERROR | Invalid request body |
| RATE_LIMITED | Too many requests |
| INTERNAL_ERROR | Server error |
