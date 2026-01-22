# Asset Management Service

A gRPC-based asset management service built with Rust, implementing Clean Architecture and CQRS (Command Query Responsibility Segregation) patterns. This project demonstrates best practices for building scalable, maintainable microservices in Rust.

## Features

- **gRPC API**: High-performance gRPC service for asset management
- **CQRS Pattern**: Separation of read and write operations
- **Clean Architecture**: Layered architecture with clear separation of concerns
- **SQLite Persistence**: Persistent data storage using SQLite
- **Comprehensive Testing**: Unit tests with mocked dependencies
- **Type Safety**: Strong typing throughout the application

## Architecture

This project follows Clean Architecture principles with the following layers:

- **Domain Layer**: Core business entities and value objects
- **Application Layer**: Use cases, commands, queries, and handlers
- **Infrastructure Layer**: Repository implementations (SQLite, In-Memory)
- **Presentation Layer**: gRPC service definitions and implementations

For detailed architecture documentation, see [ARCHITECTURE.md](./ARCHITECTURE.md).

## Prerequisites

- Rust 1.92.0 or later
- Cargo (comes with Rust)

## Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd asset-rs
```

2. Build the project:
```bash
cargo build
```

3. Run the server:
```bash
cargo run
```

The server will start on `[::1]:50051` (IPv6 localhost) by default.

## Usage

### Starting the Server

The server uses SQLite for persistent storage. The database file (`assets.db`) will be created automatically in the project root:

```bash
cargo run
```

### gRPC API

The service exposes the following gRPC operations:

- **Create**: Create a new asset
- **Get**: Retrieve an asset by ID
- **List**: List assets with pagination
- **Update**: Update an existing asset
- **Delete**: Delete an asset by ID

### Example gRPC Client

You can use any gRPC client to interact with the service. Here's an example using `grpcurl`:

```bash
# Create an asset
grpcurl -plaintext -d '{
  "name": "Office Building",
  "description": "Main office location",
  "latitude": 40.7128,
  "longitude": -74.0060
}' [::1]:50051 asset.Asset/Create

# Get an asset
grpcurl -plaintext -d '{"id": 1}' [::1]:50051 asset.Asset/Get

# List assets
grpcurl -plaintext -d '{"skip": 0, "take": 10}' [::1]:50051 asset.Asset/List

# Update an asset
grpcurl -plaintext -d '{
  "id": 1,
  "name": "Updated Name",
  "description": "Updated description",
  "latitude": 40.7128,
  "longitude": -74.0060
}' [::1]:50051 asset.Asset/Update

# Delete an asset
grpcurl -plaintext -d '{"id": 1}' [::1]:50051 asset.Asset/Delete
```

### Protocol Buffer Definitions

The gRPC service definitions are in `proto/asset.proto`. To regenerate the Rust code from the proto file:

```bash
cargo build
```

The build script (`build.rs`) automatically generates the gRPC code during compilation.

## Project Structure

```
asset-rs/
├── proto/              # Protocol Buffer definitions
├── src/
│   ├── domain/         # Domain layer (entities, value objects)
│   ├── application/    # Application layer (use cases, CQRS)
│   ├── infrastructure/ # Infrastructure layer (repositories)
│   ├── services/       # Service layer (gRPC implementations)
│   ├── grpc.rs         # Generated gRPC code
│   ├── error.rs        # Error types
│   ├── lib.rs          # Library root
│   └── main.rs         # Application entry point
├── Cargo.toml          # Rust dependencies
└── README.md           # This file
```

## Testing

Run all tests:

```bash
cargo test
```

Run only library tests:

```bash
cargo test --lib
```

The test suite includes:
- Unit tests for command handlers (with mocked repositories)
- Unit tests for query handlers (with mocked repositories)
- Integration tests for use cases (with in-memory repository)

## Database

The service uses SQLite for persistence. The database file (`assets.db`) is created automatically on first run. The schema is initialized automatically:

```sql
CREATE TABLE IF NOT EXISTS assets (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT NOT NULL,
    latitude REAL NOT NULL,
    longitude REAL NOT NULL
);
```

## Development

### Adding New Features

1. **New Entity**: See [ARCHITECTURE.md](./ARCHITECTURE.md) for detailed instructions
2. **New Use Case**: Create command/query handlers and use case in `src/application/use_cases/`
3. **New gRPC Method**: Update `proto/asset.proto` and implement in `src/services/`

### Code Organization

- **Domain Layer**: Pure business logic, no dependencies on other layers
- **Application Layer**: Orchestrates domain logic through use cases
- **Infrastructure Layer**: Implements repository traits for data persistence
- **Presentation Layer**: gRPC service implementations

## Dependencies

Key dependencies:

- **tonic**: gRPC framework for Rust
- **prost**: Protocol Buffer implementation
- **tokio**: Async runtime
- **tokio-rusqlite**: Async SQLite driver
- **thiserror**: Error handling
- **mockall**: Mocking for tests

## License

[Add your license here]

## Contributing

[Add contribution guidelines here]
