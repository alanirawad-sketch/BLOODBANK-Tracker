# 🩸 BloodBank Task Distribution System

A full-stack web application for blood banks to distribute and manage clinical tasks.
Built entirely in Rust using Actix-web.

## Quick Start

```bash
./bloodbank
```

Then open http://127.0.0.1:8080 in your browser.

## Features

- **Kanban Board** — Three-column task board: Pending / In Progress / Completed
- **Task Management** — Create tasks with priority, blood type, units, patient ID
- **Staff Assignment** — Assign tasks to staff members with live workload tracking
- **Filters & Search** — Filter by Critical, Emergency, Unassigned, or free-text search
- **Real-time Stats** — Live sidebar showing critical, pending, in-progress and completed counts
- **Staff Sidebar** — Click any staff member to filter their tasks; badge shows active task count

## Task Categories
Blood Collection · Cross Matching · Transfusion · Component Preparation ·
Quality Control · Inventory · Emergency Supply · Testing

## Priority Levels
🔴 Critical · 🟠 High · 🟡 Medium · 🟢 Low

## REST API
- GET  /api/tasks         — List all tasks (sorted by priority)
- POST /api/tasks         — Create a task
- PUT  /api/tasks/:id/assign — Assign task to staff member
- PUT  /api/tasks/:id/status — Update task status
- GET  /api/staff         — List all staff
- GET  /api/stats         — Overview counts

## Tech Stack
- **Backend**: Rust + Actix-web 4
- **State**: In-memory with parking_lot RwLock (no database required)
- **Frontend**: Single-file HTML/CSS/JS embedded in the binary (include_str!)
- **Data**: Chrono for timestamps, UUID for IDs, Serde for JSON
