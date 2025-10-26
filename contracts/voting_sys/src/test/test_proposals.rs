#![cfg(test)]

extern crate std;

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};
use crate::modules::vote_system_types::ProposalDTO;

#[test]
fn test_create_proposal_success() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create proposal using DTO
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal for voting")
    };
    
    // Create proposal (function now returns Option<Proposal>)
    let result = client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created successfully
    assert!(result.is_some());
    let proposal = result.unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
    assert_eq!(proposal.votes_in_favor.len(), 0);
    assert_eq!(proposal.votes_against.len(), 0);
    
    // Also verify by checking storage
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
}

#[test]
fn test_create_proposal_non_admin_fails() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id, admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a regular user
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Regular User"));

    // Try to create proposal as non-admin
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_002"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This should fail")
    };
    
    // Create proposal (should fail silently)
    let result = client.create_proposal(&user_id, &proposal_dto);
    
    // Verify no proposal was created
    assert!(result.is_none());
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 0);
}

#[test]
fn test_create_multiple_proposals() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create first proposal
    let proposal1_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "First Proposal"),
        description: String::from_str(&env, "This is the first proposal")
    };
    
    // Create second proposal
    let proposal2_dto = ProposalDTO {
        id: String::from_str(&env, "prop_002"),
        title: String::from_str(&env, "Second Proposal"),
        description: String::from_str(&env, "This is the second proposal")
    };
    
    // Create both proposals
    let result1 = client.create_proposal(&admin_id, &proposal1_dto);
    let result2 = client.create_proposal(&admin_id, &proposal2_dto);
    
    // Verify both proposals were created successfully
    assert!(result1.is_some());
    assert!(result2.is_some());
    
    let proposal1 = result1.unwrap();
    let proposal2 = result2.unwrap();
    
    // Verify first proposal
    assert_eq!(proposal1.id, proposal1_dto.id);
    assert_eq!(proposal1.title, proposal1_dto.title);
    assert_eq!(proposal1.description, proposal1_dto.description);
    
    // Verify second proposal
    assert_eq!(proposal2.id, proposal2_dto.id);
    assert_eq!(proposal2.title, proposal2_dto.title);
    assert_eq!(proposal2.description, proposal2_dto.description);
    
    // Also verify by checking storage
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 2);
}

#[test]
fn test_create_proposal_with_special_characters() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create proposal with special characters
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_especial_001"),
        title: String::from_str(&env, "Propuesta con Acentos: ñáéíóú"),
        description: String::from_str(&env, "Descripción con caracteres especiales: @#$%^&*()")
    };
    
    let result = client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created successfully
    assert!(result.is_some());
    let proposal = result.unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
    
    // Also verify by checking storage
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
}

#[test]
fn test_create_proposal_with_long_strings() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create proposal with long strings
    let long_title = String::from_str(&env, "This is a very long title that contains many characters and should still work properly in our voting system");
    let long_description = String::from_str(&env, "This is a very long description that contains many characters and should still work properly in our voting system. It includes multiple sentences and various punctuation marks to test the system's ability to handle longer text content.");
    
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_long_001"),
        title: long_title,
        description: long_description
    };
    
    let result = client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created successfully
    assert!(result.is_some());
    let proposal = result.unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
    
    // Also verify by checking storage
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
}

#[test]
fn test_create_proposal_empty_storage() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Verify no proposals exist initially
    let initial_proposals = client.get_all_proposals();
    assert_eq!(initial_proposals.len(), 0);
    
    // Create proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "First Proposal"),
        description: String::from_str(&env, "This is the first proposal")
    };
    
    let result = client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created successfully
    assert!(result.is_some());
    let proposal = result.unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
    
    // Also verify by checking storage
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
}

#[test]
fn test_create_proposal_duplicate_ids() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create first proposal
    let proposal1_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "First Proposal"),
        description: String::from_str(&env, "This is the first proposal")
    };
    
    // Create second proposal with same ID
    let proposal2_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"), // Same ID
        title: String::from_str(&env, "Second Proposal"),
        description: String::from_str(&env, "This is the second proposal")
    };
    
    // Create first proposal
    let result1 = client.create_proposal(&admin_id, &proposal1_dto);
    assert!(result1.is_some());
    
    // Try to create second proposal with same ID (should fail)
    let result2 = client.create_proposal(&admin_id, &proposal2_dto);
    assert!(result2.is_none()); // Should fail because ID already exists
    
    // Verify only one proposal was created
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
    
    // Verify the first proposal is the one that was created
    let proposal = proposals.get(0).unwrap();
    assert_eq!(proposal.id, proposal1_dto.id);
    assert_eq!(proposal.title, proposal1_dto.title);
    assert_eq!(proposal.description, proposal1_dto.description);
}

#[test]
fn test_create_proposal_vote_initialization() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let result = client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created successfully
    assert!(result.is_some());
    let proposal = result.unwrap();
    assert_eq!(proposal.votes_in_favor.len(), 0);
    assert_eq!(proposal.votes_against.len(), 0);
    
    // Also verify by checking storage
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
}

#[test]
fn test_create_proposal_duplicate_prevention_comprehensive() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create first proposal
    let proposal1_dto = ProposalDTO {
        id: String::from_str(&env, "unique_prop_001"),
        title: String::from_str(&env, "First Unique Proposal"),
        description: String::from_str(&env, "This is the first unique proposal")
    };
    
    let result1 = client.create_proposal(&admin_id, &proposal1_dto);
    assert!(result1.is_some());
    
    // Try to create proposal with same ID but different content
    let proposal2_dto = ProposalDTO {
        id: String::from_str(&env, "unique_prop_001"), // Same ID
        title: String::from_str(&env, "Different Title"),
        description: String::from_str(&env, "Different Description")
    };
    
    let result2 = client.create_proposal(&admin_id, &proposal2_dto);
    assert!(result2.is_none()); // Should fail due to duplicate ID
    
    // Create proposal with different ID (should succeed)
    let proposal3_dto = ProposalDTO {
        id: String::from_str(&env, "unique_prop_002"), // Different ID
        title: String::from_str(&env, "Second Unique Proposal"),
        description: String::from_str(&env, "This is the second unique proposal")
    };
    
    let result3 = client.create_proposal(&admin_id, &proposal3_dto);
    assert!(result3.is_some());
    
    // Verify only 2 proposals were created (first and third)
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 2);
    
    // Verify the proposals have different IDs
    let proposal1 = proposals.get(0).unwrap();
    let proposal2 = proposals.get(1).unwrap();
    assert_ne!(proposal1.id, proposal2.id);
    assert_eq!(proposal1.id, proposal1_dto.id);
    assert_eq!(proposal2.id, proposal3_dto.id);
}
