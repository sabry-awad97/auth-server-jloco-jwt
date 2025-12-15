//! Integration tests for the Auth Server API
//!
//! These tests use reqwest to make real HTTP requests to a running server.
//! They test the full request/response cycle including serialization.

#![allow(dead_code)]

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serial_test::serial;

/// Base URL for the test server
const BASE_URL: &str = "http://localhost:5150";

// ============================================================================
// Request/Response DTOs for tests
// ============================================================================

#[derive(Debug, Serialize)]
struct RegisterRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize)]
struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
struct AuthResponse {
    id: String,
    email: String,
    token: String,
}

#[derive(Debug, Deserialize)]
struct UserResponse {
    id: String,
    email: String,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    token: String,
}

#[derive(Debug, Deserialize)]
struct ErrorResponse {
    error: String,
    code: u16,
}

// ============================================================================
// Test Helpers
// ============================================================================

/// Create a configured HTTP client for tests
fn create_client() -> Client {
    Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .expect("Failed to create HTTP client")
}

/// Generate a unique test email
fn unique_email() -> String {
    format!("test_{}@example.com", uuid::Uuid::new_v4())
}

// ============================================================================
// Registration Tests
// ============================================================================

#[tokio::test]
#[serial]
#[ignore = "Requires running server - run with: cargo test -- --ignored"]
async fn test_register_success() {
    let client = create_client();
    let email = unique_email();

    let response = client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: email.clone(),
            password: "SecurePass123".to_string(),
        })
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 200, "Expected 200 OK");

    let body: AuthResponse = response.json().await.expect("Failed to parse response");
    assert_eq!(body.email, email);
    assert!(!body.token.is_empty(), "Token should not be empty");
    assert!(!body.id.is_empty(), "ID should not be empty");
}

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_register_weak_password_rejected() {
    let client = create_client();

    let response = client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: unique_email(),
            password: "weak".to_string(), // Too short, no uppercase/digits
        })
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 400, "Expected 400 Bad Request");

    let body: ErrorResponse = response.json().await.expect("Failed to parse error");
    assert!(
        body.error.contains("Password"),
        "Error should mention password"
    );
}

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_register_duplicate_email_rejected() {
    let client = create_client();
    let email = unique_email();

    // First registration should succeed
    let first_response = client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: email.clone(),
            password: "SecurePass123".to_string(),
        })
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(first_response.status(), 200);

    // Second registration with same email should fail
    let second_response = client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: email.clone(),
            password: "AnotherPass123".to_string(),
        })
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(second_response.status(), 409, "Expected 409 Conflict");
}

// ============================================================================
// Login Tests
// ============================================================================

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_login_success() {
    let client = create_client();
    let email = unique_email();
    let password = "SecurePass123".to_string();

    // First register
    client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: email.clone(),
            password: password.clone(),
        })
        .send()
        .await
        .expect("Failed to register");

    // Then login
    let response = client
        .post(format!("{}/api/auth/login", BASE_URL))
        .json(&LoginRequest {
            email: email.clone(),
            password,
        })
        .send()
        .await
        .expect("Failed to send login request");

    assert_eq!(response.status(), 200, "Expected 200 OK");

    let body: AuthResponse = response.json().await.expect("Failed to parse response");
    assert_eq!(body.email, email);
    assert!(!body.token.is_empty());
}

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_login_invalid_credentials() {
    let client = create_client();

    let response = client
        .post(format!("{}/api/auth/login", BASE_URL))
        .json(&LoginRequest {
            email: "nonexistent@example.com".to_string(),
            password: "WrongPass123".to_string(),
        })
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 401, "Expected 401 Unauthorized");
}

// ============================================================================
// Protected Endpoint Tests
// ============================================================================

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_me_endpoint_with_valid_token() {
    let client = create_client();
    let email = unique_email();

    // Register and get token
    let register_response = client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: email.clone(),
            password: "SecurePass123".to_string(),
        })
        .send()
        .await
        .expect("Failed to register");

    let auth: AuthResponse = register_response.json().await.expect("Failed to parse");

    // Access protected endpoint
    let response = client
        .get(format!("{}/api/auth/me", BASE_URL))
        .header("Authorization", format!("Bearer {}", auth.token))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 200);

    let body: UserResponse = response.json().await.expect("Failed to parse");
    assert_eq!(body.email, email);
}

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_me_endpoint_without_token() {
    let client = create_client();

    let response = client
        .get(format!("{}/api/auth/me", BASE_URL))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 401, "Expected 401 Unauthorized");
}

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_me_endpoint_with_invalid_token() {
    let client = create_client();

    let response = client
        .get(format!("{}/api/auth/me", BASE_URL))
        .header("Authorization", "Bearer invalid.token.here")
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 401, "Expected 401 Unauthorized");
}

// ============================================================================
// Token Refresh Tests
// ============================================================================

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_refresh_token() {
    let client = create_client();
    let email = unique_email();

    // Register and get token
    let register_response = client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: email.clone(),
            password: "SecurePass123".to_string(),
        })
        .send()
        .await
        .expect("Failed to register");

    let auth: AuthResponse = register_response.json().await.expect("Failed to parse");

    // Refresh token
    let response = client
        .post(format!("{}/api/auth/refresh", BASE_URL))
        .header("Authorization", format!("Bearer {}", auth.token))
        .send()
        .await
        .expect("Failed to send request");

    assert_eq!(response.status(), 200);

    let body: TokenResponse = response.json().await.expect("Failed to parse");
    assert!(!body.token.is_empty());
    // The new token should be different (different iat timestamp)
}

// ============================================================================
// Full Flow Integration Test
// ============================================================================

#[tokio::test]
#[serial]
#[ignore = "Requires running server"]
async fn test_complete_auth_flow() {
    let client = create_client();
    let email = unique_email();
    let password = "SecurePass123".to_string();

    // Step 1: Register
    println!("Step 1: Registering user...");
    let register_response = client
        .post(format!("{}/api/auth/register", BASE_URL))
        .json(&RegisterRequest {
            email: email.clone(),
            password: password.clone(),
        })
        .send()
        .await
        .expect("Failed to register");

    assert_eq!(register_response.status(), 200);
    let register_auth: AuthResponse = register_response.json().await.unwrap();
    println!("  ✓ User registered with ID: {}", register_auth.id);

    // Step 2: Login with the credentials
    println!("Step 2: Logging in...");
    let login_response = client
        .post(format!("{}/api/auth/login", BASE_URL))
        .json(&LoginRequest {
            email: email.clone(),
            password,
        })
        .send()
        .await
        .expect("Failed to login");

    assert_eq!(login_response.status(), 200);
    let login_auth: AuthResponse = login_response.json().await.unwrap();
    println!("  ✓ Login successful");

    // Step 3: Access protected endpoint
    println!("Step 3: Accessing /me endpoint...");
    let me_response = client
        .get(format!("{}/api/auth/me", BASE_URL))
        .header("Authorization", format!("Bearer {}", login_auth.token))
        .send()
        .await
        .expect("Failed to get user");

    assert_eq!(me_response.status(), 200);
    let user: UserResponse = me_response.json().await.unwrap();
    assert_eq!(user.email, email);
    println!("  ✓ User data retrieved: {}", user.email);

    // Step 4: Refresh token
    println!("Step 4: Refreshing token...");
    let refresh_response = client
        .post(format!("{}/api/auth/refresh", BASE_URL))
        .header("Authorization", format!("Bearer {}", login_auth.token))
        .send()
        .await
        .expect("Failed to refresh");

    assert_eq!(refresh_response.status(), 200);
    let new_token: TokenResponse = refresh_response.json().await.unwrap();
    println!("  ✓ Token refreshed");

    // Step 5: Use new token to access protected endpoint
    println!("Step 5: Using new token...");
    let final_response = client
        .get(format!("{}/api/auth/me", BASE_URL))
        .header("Authorization", format!("Bearer {}", new_token.token))
        .send()
        .await
        .expect("Failed to verify new token");

    assert_eq!(final_response.status(), 200);
    println!("  ✓ New token works correctly");

    println!("\n✅ Complete auth flow test passed!");
}
