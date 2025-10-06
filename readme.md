# Hello Axum - Rust Web Service

A simple REST API built with Rust using the Axum web framework. This project demonstrates a basic user management service with OpenAPI documentation and API key authentication.

## Features

- **REST API** with user management endpoints (GET, POST)
- **API Key Authentication** middleware for protected routes
- **OpenAPI/Swagger Documentation** with auto-generated UI
- **Health Check** endpoint with uptime tracking
- **Structured Logging** with tracing support
- **Development Mode** with Swagger UI for API exploration

## API Endpoints

- `GET /` - Welcome message
- `GET /health` - Health check with uptime and version info
- `GET /api/users` - List all users (protected)
- `POST /api/users` - Create a new user (protected)
- `GET /api/users/{id}` - Get user by ID (protected)

## Authentication

Protected endpoints require an `x-api-key` header with the value `test123`.

## Usage Examples

Get a user by ID:
```bash
curl http://127.0.0.1:3000/users/42
```
Response:
```json
{"message":"User with ID: 42"}
```

Create a new user:
```bash
curl -X POST http://127.0.0.1:3000/users \
  -H "Content-Type: application/json" \
  -d '{"name": "Alice", "age": 30}'
```
Response:
```json
{"message":"Created user: Alice (Age: 30)"}
```

## Running the Application

Start the server with logging:
```bash
RUST_LOG=info cargo run --release
```

The service will be available at `http://localhost:3000`.

## Development

When `RUST_ENV=development`, Swagger UI is available at `/swagger-ui` for API exploration.