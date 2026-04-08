# CRUD Project: Rust Backend + Next.js Frontend

## Overview

This is a simple fullstack CRUD application for managing **users**, built with:

- **Backend:** Rust (Axum) + PostgreSQL  
- **Frontend:** Next.js  
- **CORS:** Tower HTTP  
- **Database:** PostgreSQL  

It demonstrates:

- Rust async web server  
- Database connection with SQLx  
- Full CRUD operations (Create, Read, Delete)  
- Frontend fetching data from backend  

---

## Project Structure
```
crud/
├── backend/ # Rust + Axum backend
└── frontend/ # Next.js frontend
```

---

## Setup & Running Locally

### Prerequisites

- Rust 1.74+  
- Cargo  
- Node.js 18+  
- PostgreSQL running  

### Backend

```bash
cd backend
cargo build
cargo run
```

- Server runs at http://localhost:3001
- Make sure .env has your DATABASE_URL

---

### Frontend

```
cd frontend
npm install
npm run dev
```
- Frontend runs at http://localhost:3000
- Calls backend API at http://localhost:3001/users

### Notes
- CORS configured for development
- Use cargo watch -x run for automatic backend reload
- Frontend useEffect fetches users on load

### Deployment
- Backend: Deploy Rust binary to cloud (Render, Fly.io, or Docker)
- Frontend: Deploy Next.js to Vercel / Netlify
- Database: Use managed PostgreSQL service (Supabase, Render, Railway)