# Frontend Page Structure — Next.js 15 + Shadcn (Static Export)

## Architecture

```
methode-frontend/
├── app/
│   ├── layout.tsx              # Root layout: fonts, metadata
│   ├── page.tsx                # Redirect / → /login
│   ├── login/
│   │   ├── page.tsx            # Login page (username + PIN)
│   │   └── layout.tsx          # Centered card layout
│   ├── dashboard/
│   │   ├── layout.tsx          # Auth gate + sidebar layout
│   │   └── page.tsx            # Family overview widget dashboard
│   ├── economy/
│   │   ├── page.tsx            # Economy: expenses table, charts, summary
│   │   ├── scan/
│   │   │   └── page.tsx        # Bill scanner (phone camera upload)
│   │   └── analysis/
│   │       └── page.tsx        # Optimization suggestions
│   ├── medical/
│   │   ├── page.tsx            # Per-member health snapshot
│   │   ├── [memberId]/
│   │   │   ├── page.tsx        # Full health dashboard (metrics, history)
│   │   │   ├── metrics/
│   │   │   │   └── page.tsx    # Log new metric
│   │   │   └── sickness/
│   │   │       └── page.tsx    # Sickness log
│   │   └── exercise/
│   │       └── page.tsx        # Exercise tracking
│   ├── diet/
│   │   ├── page.tsx            # Diet config overview + analysis
│   │   ├── config/
│   │   │   └── page.tsx        # Edit diet configuration
│   │   └── analysis/
│   │       └── page.tsx        # Nutritional analysis, charts
│   ├── objectives/
│   │   ├── page.tsx            # All objectives (filterable by member)
│   │   ├── [id]/
│   │   │   └── page.tsx        # Objective detail + schedule
│   │   └── new/
│   │       └── page.tsx        # Create objective form
│   ├── study/
│   │   ├── page.tsx            # All study plans
│   │   └── [planId]/
│   │       └── page.tsx        # Plan detail + lessons
│   └── profile/
│       └── page.tsx            # Member profile settings
├── components/
│   ├── ui/                     # Shadcn UI components
│   ├── layout/
│   │   ├── app-sidebar.tsx     # Sidebar navigation (family member switcher)
│   │   ├── site-header.tsx     # Top header with notifications bell
│   │   ├── member-switcher.tsx # Current member selector
│   │   └── auth-gate.tsx       # Session check, redirect to /login
│   ├── auth/
│   │   ├── login-form.tsx      # Username + PIN form (shadcn login block)
│   │   └── member-select.tsx   # Family member picker (multi-member family)
│   ├── economy/
│   │   ├── expense-table.tsx   # Sortable/filterable expenses
│   │   ├── expense-form.tsx    # Add/edit expense (dialog)
│   │   ├── category-chart.tsx  # Spending by category (pie/bar)
│   │   ├── summary-cards.tsx   # Total, by category, by member
│   │   ├── scan-upload.tsx     # Bill image upload with preview
│   │   └── optimization-list.tsx # Agent suggestions list
│   ├── medical/
│   │   ├── metric-chart.tsx    # Trend line chart (weight, sleep, etc.)
│   │   ├── metric-form.tsx     # Quick log metric
│   │   ├── health-snapshot.tsx # Current vitals card
│   │   └── sickness-log.tsx    # Sickness timeline
│   ├── diet/
│   │   ├── category-cards.tsx  # Diet category toggles
│   │   ├── analysis-charts.tsx # Nutritional breakdown visualization
│   │   ├── fasting-config.tsx  # Fasting hours/meals config
│   │   └── member-override.tsx # Per-member diet customization
│   ├── objectives/
│   │   ├── objective-card.tsx  # Objective summary card
│   │   ├── schedule-timeline.tsx # Daily/weekly schedule view
│   │   ├── progress-bar.tsx    # Progress indicator
│   │   └── objective-form.tsx  # Create/edit objective
│   ├── study/
│   │   ├── plan-card.tsx       # Study plan card
│   │   ├── lesson-viewer.tsx   # Lesson content display
│   │   └── voice-player.tsx    # Voice message playback
│   └── shared/
│       ├── notifications-popover.tsx # Notification bell dropdown
│       ├── agent-status.tsx    # Agent online/offline indicator
│       └── suggestion-dialog.tsx # Confirmation dialog for agent suggestions
├── lib/
│   ├── api-client.ts           # Typed fetch wrapper around Rust API
│   ├── auth.ts                 # Session check, login/logout functions
│   ├── types.ts                # Shared TypeScript types (from api-contracts)
│   └── utils.ts                # cn() helper, date formatting, etc.
├── hooks/
│   ├── use-auth.ts             # Auth state hook
│   ├── use-notifications.ts    # SSE/polling for agent notifications
│   └── use-polling.ts          # Generic polling hook for live data
├── public/
│   └── placeholder.svg         # Placeholder images
├── next.config.ts
├── components.json             # Shadcn config
├── tailwind.config.ts
├── tsconfig.json
└── package.json
```

---

## Routing & Auth Flow

```
/ → redirect → /login

/login → member select → enter PIN → POST /api/v1/auth/login
  │
  ├─ success → set session cookie → redirect /dashboard
  │
  └─ failure → show error, retry

/* (all other routes) → AuthGate (check session)
  │
  ├─ valid session → render page
  │
  └─ no session → redirect /login
```

---

## Layout Architecture

```
RootLayout
└─ <html> <body> {children}
   │
   ├─ /login
   │  └─ CenteredLayout → LoginPage
   │
   └─ /* (authenticated)
      └─ AuthenticatedLayout
         ├─ SiteHeader
         │  ├─ MemberSwitcher
         │  ├─ NotificationsPopover
         │  └─ AgentStatus
         ├─ AppSidebar
         │  ├─ Economy link
         │  ├─ Medical link
         │  ├─ Diet link
         │  ├─ Objectives link
         │  ├─ Study link
         │  └─ Profile link
         └─ {children} (page content)
```

---

## Shadcn Components Needed

### From registry (via `npx shadcn add`)
| Component | Block | Purpose |
|-----------|-------|---------|
| login-01 | Login | Login form UI |
| sidebar-01 | Sidebar | App sidebar navigation |
| dashboard-01 | Dashboard | Stats cards, charts, data table layout |
| chart-area-interactive | Charts | Time-series medical/diet charts |

### Custom components (to build)
| Component | Based on | Purpose |
|-----------|----------|---------|
| member-switcher | select + avatar | Current family member selector |
| expense-table | data-table | Sortable/filterable expense list |
| metric-chart | chart + recharts | Health metric trends |
| analysis-charts | chart + recharts | Nutritional breakdown |
| schedule-timeline | card + calendar | Objective daily schedule |
| suggestions-popover | popover | Agent-initiated suggestions |
| notifications-popover | popover | Notification bell dropdown |
| scan-upload | dialog + dropzone | Bill photo upload |

---

## Data Fetching Pattern

Since Next.js is static-exported, all data is fetched client-side from the Rust API:

```typescript
// lib/api-client.ts — typed fetch wrapper
async function api<T>(path: string, options?: RequestInit): Promise<T> {
  const res = await fetch(`/api/v1${path}`, {
    credentials: "include",
    headers: { "Content-Type": "application/json", ...options?.headers },
    ...options,
  })
  if (!res.ok) throw new ApiError(res.status, await res.json())
  return res.json()
}
```

### Agent Live Updates
Two options — for static export, polling is simplest:
- **Polling** (recommended for v1): `usePolling('/notifications', 30s)` via custom hook
- **WebSocket** (optional for v2): Separate WS connection to Rust backend for real-time updates

---

## Tech Stack Summary

| Requirement | Choice |
|-------------|--------|
| Framework | Next.js 15 (App Router) |
| UI Library | Shadcn UI (Radix primitives) |
| Styling | Tailwind CSS v4 |
| Icons | Lucide React |
| Charts | Recharts (via shadcn chart blocks) |
| Build Output | Static export (`next export` → `out/`) |
| Form Validation | Zod (client + server compatible) |
| HTTP Client | Native fetch (no axios needed) |
| Server | Rust axum serves the static files + API |
