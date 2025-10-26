#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};
use crate::modules::vote_system_types::UserRoles;

#[test]
fn test_constructor_creates_admin() {
    let env = Env::default();
    
    // Create admin using the new constructor signature
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with (Address, String) tuple
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);
    
    // Verify that the admin was created
    assert!(client.is_admin(&admin_id));
    assert!(client.admin_exists(&admin_id));
}

#[test]
fn test_create_user_success() {
    let env = Env::default();
    
    // Create initial admin using the new constructor signature
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with (Address, String) tuple
    let contract_id = env.register(Contract, (admin_id, admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Test successful user creation
    let id = Address::generate(&env); // Generate a test address
    let name = String::from_str(&env, "John Doe");
    
    let result = client.create_user(&id, &name);
    
    // Should return Some(User)
    assert!(result.is_some());
    let user = result.unwrap();
    assert_eq!(user.id, id);
    assert_eq!(user.name, name);
    assert_eq!(user.role, UserRoles::User);
}

#[test]
fn test_create_user_empty_name() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    // Test with empty name
    let id = Address::generate(&env);
    let empty_name = String::from_str(&env, "");
    
    let result = client.create_user(&id, &empty_name);
    
    // Should return None for empty name
    assert!(result.is_none());
}

#[test]
fn test_create_multiple_users() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    // Create first user
    let id1 = Address::generate(&env);
    let name1 = String::from_str(&env, "Alice");
    let result1 = client.create_user(&id1, &name1);
    assert!(result1.is_some());

    // Create second user
    let id2 = Address::generate(&env);
    let name2 = String::from_str(&env, "Bob");
    let result2 = client.create_user(&id2, &name2);
    assert!(result2.is_some());
    
    // Verify first user
    let user1 = result1.unwrap();
    assert_eq!(user1.id, id1);
    assert_eq!(user1.name, name1);
    assert_eq!(user1.role, UserRoles::User);
    
    // Verify second user
    let user2 = result2.unwrap();
    assert_eq!(user2.id, id2);
    assert_eq!(user2.name, name2);
    assert_eq!(user2.role, UserRoles::User);
}

#[test]
fn test_create_user_with_special_characters() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    // Test with special characters in name
    let id = Address::generate(&env);
    let name = String::from_str(&env, "José María O'Connor-Smith");
    
    let result = client.create_user(&id, &name);
    
    // Should succeed with special characters
    assert!(result.is_some());
    let user = result.unwrap();
    assert_eq!(user.id, id);
    assert_eq!(user.name, name);
    assert_eq!(user.role, UserRoles::User);
}

#[test]
fn test_create_user_long_strings() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    // Test with long strings
    let id = Address::generate(&env);
    let long_name = String::from_str(&env, "Very Long Name That Contains Many Characters And Should Still Work");
    
    let result = client.create_user(&id, &long_name);
    
    // Should succeed with long strings
    assert!(result.is_some());
    let user = result.unwrap();
    assert_eq!(user.id, id);
    assert_eq!(user.name, long_name);
    assert_eq!(user.role, UserRoles::User);
}

#[test]
fn test_create_user_duplicate_address() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    let id = Address::generate(&env);
    let name1 = String::from_str(&env, "Alice");
    let name2 = String::from_str(&env, "Bob");
    
    // Create first user
    let result1 = client.create_user(&id, &name1);
    assert!(result1.is_some());
    
    // Try to create second user with same address
    let result2 = client.create_user(&id, &name2);
    assert!(result2.is_none()); // Should fail because address already exists
}

#[test]
fn test_user_exists() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    let id = Address::generate(&env);
    let name = String::from_str(&env, "Alice");
    
    // User shouldn't exist initially
    assert!(!client.user_exists(&id));
    
    // Create user
    let result = client.create_user(&id, &name);
    assert!(result.is_some());
    
    // User should exist now
    assert!(client.user_exists(&id));
}

#[test]
fn test_create_user_different_addresses() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    // Test creating users with different addresses
    let id1 = Address::generate(&env);
    let name1 = String::from_str(&env, "Alice");
    let result1 = client.create_user(&id1, &name1);
    assert!(result1.is_some());

    let id2 = Address::generate(&env);
    let name2 = String::from_str(&env, "Bob");
    let result2 = client.create_user(&id2, &name2);
    assert!(result2.is_some());

    // Users should have different addresses
    let user1 = result1.unwrap();
    let user2 = result2.unwrap();
    assert_ne!(user1.id, user2.id);
    assert_eq!(user1.id, id1);
    assert_eq!(user2.id, id2);
}

#[test]
fn test_create_user_address_validation() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    // Test with valid address
    let id = Address::generate(&env);
    let name = String::from_str(&env, "John Doe");
    
    let result = client.create_user(&id, &name);
    assert!(result.is_some());
    
    let user = result.unwrap();
    assert_eq!(user.id, id);
    assert_eq!(user.name, name);
    assert_eq!(user.role, UserRoles::User);
}

#[test]
fn test_create_user_storage_persistence() {
    let env = Env::default();
    let contract_id = env.register(Contract, (Address::generate(&env), String::from_str(&env, "Admin")));
    let client = ContractClient::new(&env, &contract_id);

    // Create a user
    let id = Address::generate(&env);
    let name = String::from_str(&env, "Persistent User");
    let result = client.create_user(&id, &name);
    assert!(result.is_some());

    // Verify user was created successfully
    let user = result.unwrap();
    assert_eq!(user.id, id);
    assert_eq!(user.name, name);
    assert_eq!(user.role, UserRoles::User);
}

#[test]
fn test_admin_exists_function() {
    let env = Env::default();
    
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);
    
    // Admin should exist
    assert!(client.admin_exists(&admin_id));
    
    // Non-admin address should not exist as admin
    let non_admin_id = Address::generate(&env);
    assert!(!client.admin_exists(&non_admin_id));
}