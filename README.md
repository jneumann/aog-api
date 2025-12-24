🛡️ Grievance Tracker API

A secure, modular REST API built with Rust, Actix-web, and SQLx. This application allows users to register, log in via JWT, and manage a private database of "People" and "Grievances" filed against them.
🚀 Features

    Secure Auth: User registration and login with Argon2 password hashing.

    JWT Middleware: Automated identity extraction via Actix FromRequest.

    Relational Data: Track "People" and associate them with specific "Grievances."

    Many-to-Many: One grievance can involve multiple people via a junction table.

    Automatic Timestamps: Tracking when grievances were created and last updated.

    Ownership Isolation: Users can only see, edit, or delete data they created.

🛠️ Tech Stack
Component	Technology
Language	Rust
Web Framework	Actix-web 4.0
Database	SQLite
SQL Toolkit	SQLx (Asynchronous)
Security	Argon2 & JSON Web Tokens (JWT)
Date/Time	Chrono
📂 Project Structure
Plaintext

src/
├── main.rs          # Server entry point & route configuration
├── db.rs            # Database initialization & table schema
├── auth.rs          # JWT generation & Middleware extractor
├── models.rs        # Shared Structs (DB models & API requests)
└── handlers/        # Business logic separated by domain
    ├── mod.rs       # Module exports
    ├── auth.rs      # Register & Login
    ├── people.rs    # "People" CRUD
    └── grievances.rs # "Grievances" CRUD with M2M logic

🏁 Getting Started
1. Prerequisites

    Rust (latest stable)

    SQLite installed locally (optional, the app creates the file automatically)

2. Installation

Clone the repository and install dependencies:
Bash

cargo build

3. Running the Server

The server defaults to port 7878.
Bash

cargo run

📡 API Endpoints
Authentication
Method	Endpoint	Description
POST	/register	Create a new account
POST	/login	Returns a JWT token
Protected API (/api/*)

Requires Authorization: Bearer <token> header.
Method	Endpoint	Description
GET	/api/people	List all people you've added
POST	/api/people	Add a new person
POST	/api/grievances	Create a grievance (links to person IDs)
GET	/api/grievances	Get all grievances with names of people
GET	/api/grievances/filter/{id}	Filter grievances by a specific person
🧪 Testing

We use integration tests to ensure user isolation. To run the test suite (including the unauthorized access check):
Bash

cargo test

📝 Usage Example (cURL)

1. Create a Grievance:
Bash

curl -X POST http://127.0.0.1:7878/api/grievances \
  -H "Authorization: Bearer YOUR_JWT_HERE" \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Stole my lunch",
    "description": "Took the lasagna from the breakroom fridge.",
    "person_ids": [1, 4]
  }'

Is there anything specific you'd like to add to the README, like a "Future Roadmap" section or deployment instructions for Docker?