# Architecture Documentation

This document describes the architecture, design patterns, and code organization of the Asset Management Service.

## Table of Contents

1. [Architecture Overview](#architecture-overview)
2. [Clean Architecture Layers](#clean-architecture-layers)
3. [CQRS Pattern](#cqrs-pattern)
4. [Use Case Pattern](#use-case-pattern)
5. [Repository Pattern](#repository-pattern)
6. [Adding a New Entity](#adding-a-new-entity)
7. [Code Flow Examples](#code-flow-examples)

## Architecture Overview

This project implements **Clean Architecture** with **CQRS** (Command Query Responsibility Segregation) principles. The architecture is organized into distinct layers with clear dependency rules:

```
┌─────────────────────────────────────┐
│     Presentation Layer (gRPC)       │
│         services/                   │
└──────────────┬──────────────────────┘
               │
┌──────────────▼──────────────────────┐
│     Application Layer               │
│  use_cases/ commands/ queries/      │
└──────────────┬──────────────────────┘
               │
┌──────────────▼──────────────────────┐
│        Domain Layer                 │
│    entities/ value_objects/         │
└─────────────────────────────────────┘
               ▲
┌──────────────┴──────────────────────┐
│    Infrastructure Layer             │
│      repositories/                  │
└─────────────────────────────────────┘
```

### Dependency Rule

**Inner layers must not depend on outer layers.** This means:
- Domain layer has no dependencies
- Application layer depends only on Domain
- Infrastructure layer depends on Application and Domain
- Presentation layer depends on Application and Domain

## Clean Architecture Layers

### 1. Domain Layer (`src/domain/`)

The core business logic with no external dependencies.

**Components:**
- **Entities** (`entities.rs`): Core business objects (e.g., `Asset`)
- **Value Objects** (`value_objects.rs`): Immutable objects with validation (e.g., `Location`)

**Example Entity:**
```rust
pub struct Asset {
    id: u32,
    name: String,
    description: String,
    location: Location,  // Value object
}

impl Entity for Asset {
    type Id = u32;
    fn id(&self) -> &Self::Id { &self.id }
}
```

**Characteristics:**
- Pure Rust types, no async
- Business rules and validation
- No knowledge of persistence or external systems

### 2. Application Layer (`src/application/`)

Orchestrates domain logic through use cases, commands, and queries.

**Components:**
- **Use Cases** (`use_cases/`): Application-specific business logic
- **Commands** (`commands/`): Write operations (state changes)
- **Queries** (`queries/`): Read operations (data retrieval)
- **Command Handlers** (`command_handlers/`): Execute commands
- **Query Handlers** (`query_handlers/`): Execute queries
- **Repository Traits** (`repository.rs`): Data access abstractions

**Key Traits:**
```rust
// CQRS Traits
pub trait Command: Send + Sync {}
pub trait Query: Send + Sync { type Response: Send; }

pub trait UseCase: Send + Sync {
    type Request: Send;
    type Response: Send;
    type Error: std::error::Error + Send + Sync;
    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error>;
}
```

### 3. Infrastructure Layer (`src/infrastructure/`)

Implements repository traits for data persistence.

**Components:**
- **SqliteAssetRepository**: SQLite-based persistence
- **InMemoryAssetRepository**: In-memory storage (test-only)

**Repository Traits:**
```rust
// Read-only operations
pub trait ReadRepository<T: Entity>: Send + Sync {
    async fn get_by_id(&self, id: T::Id) -> AppResult<Option<T>>;
    async fn list(&self, skip: usize, take: usize) -> AppResult<Vec<T>>;
    async fn count(&self) -> AppResult<usize>;
}

// Write operations (extends ReadRepository)
pub trait Repository<T: Entity>: ReadRepository<T> {
    async fn add(&self, entity: T) -> AppResult<T>;
    async fn update(&self, entity: T) -> AppResult<T>;
    async fn delete(&self, id: T::Id) -> AppResult<()>;
}
```

### 4. Presentation Layer (`src/services/`)

gRPC service implementations that delegate to use cases.

**Components:**
- **AssetService**: Service factory that wires dependencies
- **asset.rs**: gRPC trait implementation

## CQRS Pattern

**CQRS** (Command Query Responsibility Segregation) separates read and write operations:

### Commands (Write Operations)

Commands represent state-changing operations:

```rust
// src/application/commands/create_asset.rs
pub struct CreateAssetCommand {
    pub name: String,
    pub description: String,
    pub latitude: f64,
    pub longitude: f64,
}

impl Command for CreateAssetCommand {}
```

**Command Handler:**
```rust
// src/application/command_handlers/create_asset.rs
pub struct CreateAssetCommandHandler {
    repository: Arc<RwLock<Box<dyn Repository<Asset>>>>,
}

#[async_trait::async_trait]
impl CommandHandler<CreateAssetCommand> for CreateAssetCommandHandler {
    type Error = crate::Error;
    
    async fn handle(&self, command: CreateAssetCommand) -> Result<(), Self::Error> {
        // 1. Create domain entity
        let asset = Asset::new(id, &command.name, ...)?;
        
        // 2. Persist via repository
        self.repository.read().await.add(asset).await?;
        
        Ok(())
    }
}
```

### Queries (Read Operations)

Queries represent read-only data retrieval:

```rust
// src/application/queries/get_asset.rs
pub struct GetAssetQuery {
    pub id: u32,
}

impl Query for GetAssetQuery {
    type Response = Option<Asset>;
}
```

**Query Handler:**
```rust
// src/application/query_handlers/get_asset.rs
pub struct GetAssetQueryHandler {
    repository: Arc<RwLock<Box<dyn ReadRepository<Asset>>>>,
}

#[async_trait::async_trait]
impl QueryHandler<GetAssetQuery> for GetAssetQueryHandler {
    type Error = crate::Error;
    
    async fn handle(&self, query: GetAssetQuery) -> Result<Option<Asset>, Self::Error> {
        self.repository.read().await.get_by_id(query.id).await
    }
}
```

### Why CQRS?

- **Separation of Concerns**: Read and write operations have different requirements
- **Scalability**: Can scale reads and writes independently
- **Flexibility**: Different repositories for reads vs writes (future: read replicas)
- **Testability**: Easier to mock and test

## Use Case Pattern

Use cases orchestrate commands and queries, acting as the application's entry point:

```rust
// src/application/use_cases/asset/create.rs
pub struct CreateAssetUseCase {
    command_handler: CreateAssetCommandHandler,
}

#[async_trait::async_trait]
impl UseCase for CreateAssetUseCase {
    type Request = CreateAssetRequest;  // gRPC request
    type Response = CreateAssetResponse; // gRPC response
    type Error = crate::Error;
    
    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        // 1. Convert gRPC request to command
        let command = CreateAssetCommand {
            name: request.name,
            description: request.description,
            latitude: request.latitude,
            longitude: request.longitude,
        };
        
        // 2. Execute command via handler
        let id = self.command_handler.handle_with_result(command).await?;
        
        // 3. Return gRPC response
        Ok(CreateAssetResponse { id })
    }
}
```

**Benefits:**
- Single responsibility per use case
- Direct use of gRPC types (no intermediate DTOs)
- Easy to test and mock
- Clear application flow

## Repository Pattern

Repositories abstract data access, allowing different implementations:

### Repository Traits

```rust
// Read-only operations
pub trait ReadRepository<T: Entity>: Send + Sync {
    async fn get_by_id(&self, id: T::Id) -> AppResult<Option<T>>;
    async fn list(&self, skip: usize, take: usize) -> AppResult<Vec<T>>;
    async fn count(&self) -> AppResult<usize>;
}

// Write operations
pub trait Repository<T: Entity>: ReadRepository<T> {
    async fn add(&self, entity: T) -> AppResult<T>;
    async fn update(&self, entity: T) -> AppResult<T>;
    async fn delete(&self, id: T::Id) -> AppResult<()>;
}
```

### Implementation Example

```rust
// src/infrastructure/sqlite_repository.rs
pub struct SqliteAssetRepository {
    connection: Arc<RwLock<Connection>>,
}

#[async_trait::async_trait]
impl Repository<Asset> for SqliteAssetRepository {
    async fn add(&self, entity: Asset) -> AppResult<Asset> {
        // SQLite implementation
    }
    // ... other methods
}
```

## Adding a New Entity

To add a new entity (e.g., `User`), follow these steps:

### Step 1: Create Domain Entity

**File:** `src/domain/entities.rs`

```rust
#[derive(Debug, Clone, PartialEq)]
pub struct User {
    id: u32,
    email: String,
    name: String,
}

impl User {
    pub fn new(id: u32, email: &str, name: &str) -> Result<Self, crate::Error> {
        // Validation logic
        Ok(Self {
            id,
            email: email.to_string(),
            name: name.to_string(),
        })
    }
    
    pub fn email(&self) -> &str { &self.email }
    pub fn name(&self) -> &str { &self.name }
}

impl Entity for User {
    type Id = u32;
    fn id(&self) -> &Self::Id { &self.id }
}
```

### Step 2: Create Commands

**File:** `src/application/commands/create_user.rs`

```rust
use crate::application::cqrs::Command;

pub struct CreateUserCommand {
    pub email: String,
    pub name: String,
}

impl Command for CreateUserCommand {}
```

**File:** `src/application/commands/mod.rs`

```rust
mod create_user;
// ... other commands

pub use create_user::CreateUserCommand;
```

### Step 3: Create Command Handlers

**File:** `src/application/command_handlers/create_user.rs`

```rust
use crate::application::{CreateUserCommand, CommandHandler, Repository};
use crate::domain::User;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct CreateUserCommandHandler {
    repository: Arc<RwLock<Box<dyn Repository<User>>>>,
    next_id: Arc<RwLock<u32>>,
}

impl CreateUserCommandHandler {
    pub fn new(repository: Arc<RwLock<Box<dyn Repository<User>>>>) -> Self {
        Self {
            repository,
            next_id: Arc::new(RwLock::new(1)),
        }
    }
    
    pub async fn handle_with_result(&self, command: CreateUserCommand) -> crate::AppResult<u32> {
        let id = {
            let mut next_id = self.next_id.write().await;
            let current_id = *next_id;
            *next_id += 1;
            current_id
        };
        
        let user = User::new(id, &command.email, &command.name)?;
        self.repository.read().await.add(user).await?;
        
        Ok(id)
    }
}

#[async_trait::async_trait]
impl CommandHandler<CreateUserCommand> for CreateUserCommandHandler {
    type Error = crate::Error;
    
    async fn handle(&self, command: CreateUserCommand) -> Result<(), Self::Error> {
        self.handle_with_result(command).await.map(|_| ())
    }
}
```

**File:** `src/application/command_handlers/mod.rs`

```rust
mod create_user;
// ... other handlers

pub use create_user::CreateUserCommandHandler;
```

### Step 4: Create Queries

**File:** `src/application/queries/get_user.rs`

```rust
use crate::application::cqrs::Query;

pub struct GetUserQuery {
    pub id: u32,
}

impl Query for GetUserQuery {
    type Response = Option<crate::domain::User>;
}
```

**File:** `src/application/queries/mod.rs`

```rust
mod get_user;
// ... other queries

pub(crate) use get_user::GetUserQuery;
```

### Step 5: Create Query Handlers

**File:** `src/application/query_handlers/get_user.rs`

```rust
use crate::application::{GetUserQuery, QueryHandler, ReadRepository};
use crate::domain::User;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct GetUserQueryHandler {
    repository: Arc<RwLock<Box<dyn ReadRepository<User>>>>,
}

impl GetUserQueryHandler {
    pub fn new(repository: Arc<RwLock<Box<dyn ReadRepository<User>>>>) -> Self {
        Self { repository }
    }
}

#[async_trait::async_trait]
impl QueryHandler<GetUserQuery> for GetUserQueryHandler {
    type Error = crate::Error;
    
    async fn handle(&self, query: GetUserQuery) -> Result<Option<User>, Self::Error> {
        self.repository.read().await.get_by_id(query.id).await
    }
}
```

**File:** `src/application/query_handlers/mod.rs`

```rust
mod get_user;
// ... other handlers

pub use get_user::GetUserQueryHandler;
```

### Step 6: Create Use Cases

**File:** `src/application/use_cases/user/create.rs`

```rust
use crate::application::{CreateUserCommand, CreateUserCommandHandler, UseCase};
use crate::grpc::{CreateUserRequest, CreateUserResponse};

pub struct CreateUserUseCase {
    command_handler: CreateUserCommandHandler,
}

impl CreateUserUseCase {
    pub fn new(command_handler: CreateUserCommandHandler) -> Self {
        Self { command_handler }
    }
}

#[async_trait::async_trait]
impl UseCase for CreateUserUseCase {
    type Request = CreateUserRequest;
    type Response = CreateUserResponse;
    type Error = crate::Error;
    
    async fn handle(&self, request: Self::Request) -> Result<Self::Response, Self::Error> {
        let command = CreateUserCommand {
            email: request.email,
            name: request.name,
        };
        
        let id = self.command_handler.handle_with_result(command).await?;
        Ok(CreateUserResponse { id })
    }
}
```

**File:** `src/application/use_cases/user/mod.rs`

```rust
mod create;
// ... other use cases

pub use create::CreateUserUseCase;
```

**File:** `src/application/use_cases.rs`

```rust
mod user;
mod asset;

pub use user::*;
pub use asset::*;

// ... UseCase trait
```

### Step 7: Create Repository Implementation

**File:** `src/infrastructure/sqlite_repository.rs`

Add `SqliteUserRepository` following the same pattern as `SqliteAssetRepository`:

```rust
pub struct SqliteUserRepository {
    connection: Arc<RwLock<Connection>>,
}

#[async_trait::async_trait]
impl Repository<User> for SqliteUserRepository {
    // Implement all methods
}
```

### Step 8: Update gRPC Proto

**File:** `proto/user.proto`

```protobuf
syntax = "proto3";
package user;

service User {
    rpc Create (CreateUserRequest) returns (CreateUserResponse);
    // ... other methods
}

message CreateUserRequest {
    string email = 1;
    string name = 2;
}

message CreateUserResponse {
    uint32 id = 1;
}
```

### Step 9: Wire Up in Services

**File:** `src/services.rs`

```rust
use crate::infrastructure::SqliteUserRepository;

impl UserService {
    pub async fn new(db_path: impl AsRef<std::path::Path> + Clone) -> crate::AppResult<Self> {
        // Create repository
        let sqlite_repo = SqliteUserRepository::new(db_path.clone()).await?;
        let repository: Arc<RwLock<Box<dyn Repository<User>>>> =
            Arc::new(RwLock::new(Box::new(sqlite_repo)));
        
        // Create handlers and use cases
        // ...
    }
}
```

## Code Flow Examples

### Creating an Asset (Write Flow)

```
1. gRPC Request → AssetService::create()
2. AssetService → CreateAssetUseCase::handle()
3. UseCase → CreateAssetCommandHandler::handle_with_result()
4. CommandHandler → Repository::add()
5. Repository → SQLite (persist)
6. Response flows back up the chain
```

### Getting an Asset (Read Flow)

```
1. gRPC Request → AssetService::get()
2. AssetService → GetAssetUseCase::handle()
3. UseCase → GetAssetQueryHandler::handle()
4. QueryHandler → ReadRepository::get_by_id()
5. Repository → SQLite (query)
6. Response flows back up the chain
```

## Best Practices

1. **Domain Layer**: Keep pure, no async, no external dependencies
2. **Application Layer**: Orchestrate, don't contain business logic
3. **Infrastructure Layer**: Implement traits, handle technical concerns
4. **Error Handling**: Use `AppResult<T>` and `Error` enum consistently
5. **Testing**: Mock repositories in unit tests, use in-memory for integration tests
6. **Visibility**: Use `pub(crate)` for internal application layer items

## Summary

This architecture provides:
- **Separation of Concerns**: Each layer has a clear responsibility
- **Testability**: Easy to mock and test each component
- **Maintainability**: Changes in one layer don't affect others
- **Scalability**: Can scale different layers independently
- **Flexibility**: Easy to swap implementations (e.g., different databases)
