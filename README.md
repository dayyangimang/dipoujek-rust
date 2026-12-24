# FlowState Dashboard

Personal productivity hub built with Rust + Alpine.js. Consolidate shortcuts, task tracking, Pomodoro timer, calendar, notes, and clock into one dashboard.

## Features

- **Quick Links Grid** - Unlimited shortcuts with categories
- **Pomodoro Timer** - 25-minute focus sessions with session counter
- **Task List** - Add, toggle, delete tasks with filter tabs
- **Weekly Calendar** - 7-day view with event management
- **Quick Notes** - Auto-save scratchpad with debounce
- **Real-time Clock** - Live date/time display
- **Dark Theme** - Gray-900 background, anti-AI-slop design
- **Responsive Layout** - Desktop, tablet, mobile support

## Tech Stack

**Backend:**
- Rust 2021 edition
- Axum 0.7 (web framework)
- Tokio 1.35 (async runtime)
- Tower-HTTP (CORS + static file serving)
- Serde/serde_json (serialization)
- Chrono (timestamps)

**Frontend:**
- HTML5 + CSS3 (Tailwind CSS v3 CDN)
- Alpine.js v3 (reactivity)
- Tabler Icons (icon library)
- LocalStorage (client-side persistence)

**Deployment:**
- Railway (Nixpacks auto-build)
- GitHub Actions (future CI/CD)

## Setup (Local Development)

```bash
# Clone repo
git clone https://github.com/yourusername/flowstate-dashboard.git
cd flowstate-dashboard

# Install Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Build & run
cargo run

# App available at http://localhost:8000
```

## Project Structure

```
flowstate-dashboard/
├── Cargo.toml              # Rust dependencies
├── src/
│   └── main.rs            # Axum server + API routes
├── public/
│   ├── index.html         # Main UI
│   ├── app.js             # Alpine.js logic
│   └── style.css          # Custom styles
├── railway.toml           # Railway config
├── .gitignore
├── .env.example
└── README.md
```

## API Endpoints

| Method | Path | Purpose |
|--------|------|---------|
| GET | `/api/health` | Health check |
| GET | `/api/shortcuts` | Get all shortcuts |
| POST | `/api/shortcuts` | Create shortcut |
| PUT | `/api/shortcuts/:id` | Update shortcut |
| DELETE | `/api/shortcuts/:id` | Delete shortcut |

## LocalStorage Keys

- `flowstate_tasks` - Task list (JSON array)
- `flowstate_notes` - Notes content
- `flowstate_timer` - Timer state + session count
- `flowstate_calendar_events` - Calendar events

## Deployment (Railway)

1. Push to GitHub (`main` branch)
2. Create Railway project: "Import from GitHub"
3. Select repo + main branch
4. Railway auto-builds via Nixpacks
5. Live at `https://flowstate-username.up.railway.app`

Health check: `curl https://flowstate-username.up.railway.app/api/health`

## Usage

1. **Shortcuts:** Click card to open, click "+ Add" to create custom
2. **Timer:** Start/pause/reset 25-min focus session
3. **Tasks:** Add task, toggle checkbox to mark done, filter by status
4. **Calendar:** Click day to see/add events
5. **Notes:** Type to auto-save (debounce 500ms)
6. **Clock:** Updates every second

All data persists in browser LocalStorage across page reloads. Backend shortcuts reset on server restart (MVP, persisted in Phase 2).

## Known Limitations (MVP)

- In-memory shortcuts (lost on restart)
- Single-user only (no authentication)
- No database (LocalStorage only)
- No multi-browser sync
- Dark theme fixed (no toggle)

## Future Roadmap (Phase 2+)

- PostgreSQL for shortcuts persistence
- Authentication + multi-user
- Drag-and-drop shortcut reorder
- Task due dates + priority
- Google Calendar sync
- Keyboard shortcuts
- Export/import tasks
- Automated Pomodoro breaks

## License

MIT

## Contributing

This is a portfolio project. For improvements, fork and submit PR.

---

**Portfolio:** Demonstrates Rust backend skills, responsive frontend, full-stack deployment to Railway. 15+ commits, Rust badge on GitHub profile.
