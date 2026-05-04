# Frontend Templates Research — Shadcn + Auth (Username + PIN)

## Overview

Research into the best starting points for a family website using Shadcn with username+PIN authentication. The backend is custom Rust; the frontend needs auth, multiple feature pages, and the ability for the agent to modify UI.

---

## 1. Shadcn Current State

- **Previous templates (archived)**: `shadcn-ui/next-template` (1.5k stars) and `shadcn-ui/taxonomy` (19.2k stars) are both **archived/deprecated**.
- **Current approach**: Use `npx shadcn@latest init` to scaffold into an existing project, or create a new one with `--name`. Supports templates: `next`, `vite`, `start`, `react-router`, `laravel`, `astro`.
- **Login blocks**: shadcn ships 5 login block variants (`login-01` through `login-05`) installable via `npx shadcn add login-01`. These provide polished login form UI components we can customize.

## 2. Framework Options

### Option A: Next.js + Shadcn (Recommended)

| Pro | Con |
|-----|-----|
| File-based routing (pages: /economy, /medical, /food, etc.) | Heavier than Vite |
| SSR/SSG for performance | Requires Node.js server or static export |
| Great DX, huge ecosystem | |
| `npx shadcn@latest init` works natively | |
| `npx create-next-app` + shadcn init is well-documented | |
| Can be static-exported and served by Rust backend | |

### Option B: Vite + React + Shadcn

| Pro | Con |
|-----|-----|
| Lighter, faster builds | No SSR |
| Simpler setup | Manual routing needed |
| Easy to serve static files from Rust backend | Less ecosystem for auth patterns |

### Option C: Vite + React Router + Shadcn

| Pro | Con |
|-----|-----|
| Client-side routing built-in | Same Vite tradeoffs |
| Lighter than Next.js | One more dependency |

## 3. Auth Strategy (Username + PIN)

Since the spec calls for **username + simple PIN** (family-style, no OAuth, no email), the auth can be lightweight:

- **Recommended**: Simple session-based auth via the Rust backend
  - Frontend: Login form (username + PIN) -> POST to Rust API
  - Backend: Validate PIN hash -> issue session cookie/JWT
  - PINs stored as bcrypt/argon2 hashes in database
  - Session in HttpOnly cookie (secure against XSS)

- **Not needed**: NextAuth.js (28k stars) — too complex, aimed at OAuth providers
- **Not needed**: Better Auth — excellent framework but overkill for family PIN auth

## 4. Recommended Starting Point

### Primary Recommendation: Next.js 15 + Shadcn

Steps to scaffold:
```bash
npx create-next-app@latest methode-frontend --typescript --tailwind --eslint
cd methode-frontend
npx shadcn@latest init -d
npx shadcn add login-01 sidebar-01
```

Rationale:
- Industry-standard Shadcn workflow
- File-based routing maps directly to feature pages
- Can be built as static export (`next export` -> `out/`) for Rust backend to serve
- Agent can modify UI by triggering rebuilds or serving HTML artifacts
- Sidebar blocks available for family member navigation

### Secondary: Vite + React + Shadcn

For a lighter setup served entirely by the Rust backend:
```bash
npm create vite@latest methode-frontend -- --template react-ts
cd methode-frontend
npx shadcn@latest init -d
```

## 5. Key Repositories Referenced

| Repo | Stars | Status | Notes |
|------|-------|--------|-------|
| shadcn-ui/ui | 114k | Active | Source of shadcn components & blocks |
| shadcn-ui/next-template | 1.5k | Archived | Deprecated, use `npx shadcn init` instead |
| shadcn-ui/taxonomy | 19.2k | Archived | Full app example, archived |
| nextauthjs/next-auth | 28.2k | Active | Too complex for simple PIN auth |
| better-auth/better-auth | Active | Auth framework, successor to NextAuth |

## 6. Summary

**Best approach**: Next.js + shadcn init + custom username/PIN auth via Rust API.
- Frontend: Next.js 15 with App Router, Shadcn UI components
- Auth: Custom form -> Rust backend -> session cookie
- Pages: /login, /economy, /medical, /food, /objectives, /study
- Layout: App sidebar navigation (shadcn sidebar blocks)
- Build output: Static export served by Rust backend, or standalone Next.js server
