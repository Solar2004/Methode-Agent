# Frontend — Next.js + Shadcn

## Stack

- **Framework**: Next.js 16 (App Router)
- **UI**: Shadcn v4 (Base UI, Radix primitives)
- **Styling**: Tailwind CSS v4 (`@theme` directives)
- **Icons**: Lucide React
- **Charts**: Recharts (via shadcn chart blocks)
- **Build**: Static export (`next build` → `out/`), served by the Rust backend

## Pages

| Route | Feature |
|-------|---------|
| `/login` | Username + PIN login |
| `/dashboard` | Family overview with stats cards, charts, data table |
| `/chat` | Agent conversation with history sidebar |
| `/economy` | Expense CRUD, bill scanner, category summary |
| `/medical` | Health metrics, sickness reports |
| `/medical/exercise` | Exercise tracking |
| `/diet` | Diet config, food logging, nutritional analysis |
| `/objectives` | Life objectives with progress and schedules |
| `/study` | Learning plans and lessons |
| `/profile` | Member settings |

## Auth

Username + PIN login via custom form. On success, the backend returns a `session_token` which the frontend stores in `localStorage` and sends as `Authorization: Bearer <token>` on all API requests. An `AuthGate` component wraps authenticated routes and redirects to `/login` if no valid session exists.

## Dev Workflow

```bash
# Start backend (port 8080)
cargo run

# Start frontend dev server (port 3000)
cd frontend && npm run dev
```

In development, `next dev` rewrites `/api/v1/*` to `localhost:8080`. In production, the Rust backend serves both the static frontend and the API at the same origin.

## Code Structure

```
frontend/src/
├── app/
│   ├── layout.tsx              # Root layout (fonts, TooltipProvider)
│   ├── page.tsx                 # Redirects to /login
│   ├── login/                   # Login page (public)
│   └── (authenticated)/         # AuthGate wrapper
│       ├── layout.tsx           # Sidebar + header layout
│       ├── chat/                # Agent conversation
│       ├── dashboard/           # Overview page
│       ├── economy/             # Expense management
│       ├── medical/             # Health + exercise
│       ├── diet/                # Nutrition
│       ├── objectives/          # Life goals
│       ├── study/               # Learning plans
│       └── profile/             # User settings
├── components/
│   ├── ui/                      # Shadcn UI components
│   ├── layout/                  # AuthGate, SiteHeader
│   ├── economy/                 # ExpenseTable, SummaryCards, ScanUpload
│   └── ...                      # Page-specific components
├── lib/
│   ├── api-client.ts            # Typed fetch wrapper (api<T>)
│   ├── auth.ts                  # Login/logout/session helpers
│   └── types.ts                 # TypeScript types matching API contracts
└── hooks/
    ├── use-auth.ts              # Auth state hook
    └── use-polling.ts           # Polling for live agent updates
```
