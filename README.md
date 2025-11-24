# Web Programming Final – Tutoring App Backend (Rust + Actix Web)

## Overview

This project implements the backend for a simple Tutoring App (EzyTutors) using Rust and Actix Web.  
It exposes a small set of RESTful endpoints to manage courses for tutors and uses an in-memory store (no database) to keep track of course data during runtime.

The code follows the Chapter 3 architecture from *Rust Servers, Services, and Apps*:
- HTTP server built with Actix Web
- Shared application state (`AppState`) for health info and course data
- Handlers and routes separated into their own modules

When running this project keep in mind that all data is stored in memory (Mutex<Vec<Course>>) and is lost when the server restarts.

There is no database, and  persistent storage in this version.

This implementation is focused on demonstrating RESTful API design and Actix Web handlers/state.

---

## Project Structure

Workspace root: `WebPrograming_Final-master/`

- `Cargo.toml`  
  - Cargo workspace definition  
  - Declares the `tutor-nodb` crate as the main member

- `src/main.rs`  
  - Simple “Hello, world!” binary (unused for the assignment; can be ignored)

- `tutor-nodb/` – **Main backend service**
  - `Cargo.toml`  
    - Package `tutor-nodb`  
    - Dependencies: `actix-web`, `actix-rt`, `serde`, `serde_json`, `chrono`  
    - `default-run = "tutor-nodb"`  
    - Defines an extra binary: `basic-server`
  - `src/main.rs`  
    - Actix HTTP server entrypoint  
    - Creates shared `AppState` (health message, visit counter, in-memory course list)  
    - Configures routes and starts the server on `127.0.0.1:3000`
  - `src/handlers.rs`  
    - HTTP handlers:
      - `health_check_handler` – `GET /health`
      - `new_course` – `POST /courses/`
      - `get_courses_for_tutor` – `GET /courses/{tutor_id}`
      - `get_course_detail` – `GET /courses/{tutor_id}/{course_id}`
    - Includes a unit test that validates the `POST /courses/` handler
  - `src/routes.rs`  
    - Route configuration:
      - `general_routes` – wires `/health`
      - `course_routes` – wires `/courses` endpoints
  - `src/models.rs`  
    - `Course` model with JSON (de)serialization:
      - `tutor_id: i32`
      - `course_id: Option<i32>`
      - `course_name: String`
      - `posted_time: Option<NaiveDateTime>`
    - `From<web::Json<Course>>` impl for convenient JSON handling
  - `src/state.rs`  
    - `AppState` shared between handlers:
      - `health_check_response: String`
      - `visit_count: Mutex<u32>`
      - `courses: Mutex<Vec<Course>>`
  - `src/bin/basic-server.rs`  
    - Simple example server from earlier in the course:
      - `GET /health` returns `"Hello. EzyTutors is alive and kicking"`  
      - Separate binary, not used by the main tutoring backend

---

## Requirements

- Rust toolchain (installed via `rustup`)
- Cargo (comes with Rust)
- Recommended: current stable Rust version

---

## How to Build and Run

From the workspace root:

```bash
cd tutor-nodb
cargo run --bin tutor-nodb
