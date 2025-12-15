<div align="center">

# 🔐 Auth Server

**A production-ready authentication API built with Rust**

[![Rust](https://img.shields.io/badge/rust-1.83%2B-orange.svg)](https://www.rust-lang.org/)
[![Loco](https://img.shields.io/badge/loco--rs-0.16-blue.svg)](https://loco.rs/)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[Features](#-features) • [Architecture](#-architecture) • [Quick Start](#-quick-start) • [API](#-api-endpoints) • [Development](#-development)

</div>

---

## ✨ Features

- 🏗️ **Hexagonal Architecture** - Clean separation of concerns
- 🔒 **Secure Authentication** - JWT tokens with Argon2 password hashing
- 🛡️ **Production Ready** - Built on battle-tested Loco.rs framework
- 📦 **PostgreSQL** - Reliable data persistence with Sea-ORM
- 🧪 **Fully Tested** - Comprehensive integration tests with reqwest
- 🐳 **Docker Ready** - One command to spin up the database

---

## 🏛️ Architecture

This project follows **Hexagonal Architecture** (Ports & Adapters) for maximum flexibility and testability.

```mermaid
flowchart TB
    subgraph External["🌐 External"]
        Client[("👤 Client")]
        DB[("🗄️ PostgreSQL")]
    end

    subgraph Web["📡 Web Layer"]
        Routes[Routes]
        Controllers[Controllers]
        Middleware[JWT Middleware]
    end

    subgraph Application["⚙️ Application Layer"]
        AuthService[Auth Service]
    end

    subgraph Domain["💎 Domain Layer"]
        User[User Entity]
        Errors[Domain Errors]
    end

    subgraph Interfaces["🔌 Interfaces Layer"]
        UserRepo["UserRepository<br/>(trait)"]
        TokenSvc["TokenService<br/>(trait)"]
    end

    subgraph Infrastructure["🏗️ Infrastructure Layer"]
        PgRepo[PgUserRepository]
        JwtSvc[JwtTokenService]
        PwdSvc[PasswordService]
    end

    Client --> Routes
    Routes --> Controllers
    Controllers --> Middleware
    Middleware --> AuthService
    AuthService --> User
    AuthService --> Errors
    AuthService --> UserRepo
    AuthService --> TokenSvc
    PgRepo -.->|implements| UserRepo
    JwtSvc -.->|implements| TokenSvc
    PgRepo --> DB
```

### 📁 Project Structure

```
src/
├── app.rs                 # Application bootstrap
├── di.rs                  # Dependency injection
├── config/
│   └── jwt.rs             # JWT configuration
├── domain/
│   ├── user.rs            # User entity
│   └── errors.rs          # Domain errors
├── interfaces/
│   ├── user_repository.rs # Repository trait
│   └── token_service.rs   # Token service trait
├── infrastructure/
│   ├── persistence/
│   │   └── pg_user_repo.rs
│   └── security/
│       ├── jwt_service.rs
│       └── password.rs
├── application/
│   └── auth_service.rs    # Use cases
└── web/
    ├── routes.rs
    ├── controllers/
    │   └── auth_controller.rs
    └── middleware/
        └── jwt_guard.rs
```

---

## 🚀 Quick Start

### Prerequisites

- **Rust** 1.83+ (Edition 2024)
- **Docker** & Docker Compose
- **Task** (optional, for task runner)

### 1️⃣ Clone & Setup

```bash
git clone <repository-url>
cd auth-server
```

### 2️⃣ Start Database

```bash
docker compose up -d
```

### 3️⃣ Run Migrations

```bash
cargo loco db migrate
```

### 4️⃣ Start Server

```bash
cargo loco start
```

The server will be running at `http://localhost:5150` 🎉

---

## 📡 API Endpoints

```mermaid
sequenceDiagram
    participant C as 👤 Client
    participant S as 🔐 Server
    participant D as 🗄️ Database

    Note over C,D: Registration Flow
    C->>S: POST /api/auth/register
    S->>D: Create user
    D-->>S: User created
    S-->>C: { id, email, token }

    Note over C,D: Login Flow
    C->>S: POST /api/auth/login
    S->>D: Find user
    D-->>S: User data
    S->>S: Verify password
    S-->>C: { id, email, token }

    Note over C,D: Protected Request
    C->>S: GET /api/auth/me<br/>Authorization: Bearer <token>
    S->>S: Validate JWT
    S->>D: Get user
    D-->>S: User data
    S-->>C: { id, email }
```

### Endpoints

| Method | Endpoint             | Auth | Description              |
| ------ | -------------------- | :--: | ------------------------ |
| `POST` | `/api/auth/register` |  ❌  | Register a new user      |
| `POST` | `/api/auth/login`    |  ❌  | Login with credentials   |
| `GET`  | `/api/auth/me`       |  ✅  | Get current user profile |
| `POST` | `/api/auth/refresh`  |  ✅  | Refresh JWT token        |

### Request/Response Examples

<details>
<summary><b>📝 Register</b></summary>

**Request:**

```bash
curl -X POST http://localhost:5150/api/auth/register \
  -H "Content-Type: application/json" \
  -d '{"email": "user@example.com", "password": "SecurePass123"}'
```

**Response:**

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "token": "eyJhbGciOiJIUzI1NiIs..."
}
```

</details>

<details>
<summary><b>🔓 Login</b></summary>

**Request:**

```bash
curl -X POST http://localhost:5150/api/auth/login \
  -H "Content-Type: application/json" \
  -d '{"email": "user@example.com", "password": "SecurePass123"}'
```

**Response:**

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "token": "eyJhbGciOiJIUzI1NiIs..."
}
```

</details>

<details>
<summary><b>👤 Get Profile</b></summary>

**Request:**

```bash
curl http://localhost:5150/api/auth/me \
  -H "Authorization: Bearer <your-token>"
```

**Response:**

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com"
}
```

</details>

---

## 🔧 Development

### Using Task Runner

```bash
# Show all available tasks
task

# Start development server
task dev

# Run tests
task test

# Run integration tests (requires running server)
task test:integration

# Check code quality
task quality

# Setup database
task setup:db
```

### Available Tasks

```mermaid
mindmap
  root((Tasks))
    Development
      dev
      watch
      run
    Building
      build
      build:release
    Testing
      test
      test:integration
      test:all
    Quality
      check
      lint
      fmt
      quality
    Database
      db:migrate
      db:reset
      db:seed
    Docker
      docker:up
      docker:down
      docker:logs
    CI/CD
      ci
      setup
```

### Environment Variables

| Variable           | Default                                                   | Description         |
| ------------------ | --------------------------------------------------------- | ------------------- |
| `DATABASE_URL`     | `postgres://postgres:password@localhost:5432/auth_server` | Database connection |
| `JWT_SECRET`       | Required                                                  | JWT signing secret  |
| `JWT_EXPIRY_HOURS` | `24`                                                      | Token expiry time   |
| `RUST_LOG`         | `info`                                                    | Log level           |

### Running Tests

```bash
# Unit tests
cargo test

# Integration tests (start server first)
cargo loco start &
cargo test -- --ignored

# All tests
cargo test -- --include-ignored
```

---

## 🔒 Security

```mermaid
flowchart LR
    subgraph Password["Password Security"]
        A[Plain Password] -->|Argon2| B[Hashed]
    end

    subgraph JWT["JWT Security"]
        C[User ID + Email] -->|HS256 Sign| D[JWT Token]
        D -->|Validate| E{Valid?}
        E -->|Yes| F[✅ Access Granted]
        E -->|No| G[❌ 401 Unauthorized]
    end
```

- **Password Hashing**: Argon2 (memory-hard, GPU-resistant)
- **JWT Tokens**: HS256 algorithm with configurable expiry
- **Protected Routes**: Middleware-based authentication

---

## 📦 Tech Stack

| Component | Technology                  |
| --------- | --------------------------- |
| Framework | [Loco.rs](https://loco.rs/) |
| Language  | Rust 1.83+ (Edition 2024)   |
| Database  | PostgreSQL 18               |
| ORM       | Sea-ORM                     |
| Auth      | JWT (jsonwebtoken)          |
| Hashing   | Argon2                      |
| HTTP      | Axum                        |

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

<div align="center">

**Built with ❤️ and 🦀 Rust**

</div>
