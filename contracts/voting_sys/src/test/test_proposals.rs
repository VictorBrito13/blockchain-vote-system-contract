#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String, testutils::MockAuth, testutils::MockAuthInvoke, IntoVal};
use crate::modules::vote_system_types::ProposalDTO;

#[test]
fn test_create_proposal_success() {
    let env = Env::default();
    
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
    
    // Mock authentication for admin - based on Stellar documentation pattern
    let mock_invoke = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let auth_binding = [
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke,
        },
    ];
    let client = client.mock_auths(&auth_binding);
    
    // Create proposal (function returns void, so we check storage)
    client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created by checking storage
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
    
    let proposal = proposals.get(0).unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
    assert_eq!(proposal.votes_in_favor.len(), 0);
    assert_eq!(proposal.votes_against.len(), 0);
}

#[test]
fn test_create_proposal_non_admin_fails() {
    let env = Env::default();
    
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
    client.create_proposal(&user_id, &proposal_dto);
    
    // Verify no proposal was created
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 0);
}

#[test]
fn test_create_multiple_proposals() {
    let env = Env::default();
    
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
    
    // Mock authentication for admin - based on Stellar documentation pattern
    let mock_invoke1 = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal1_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let mock_invoke2 = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal2_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let auth_binding = [
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke1,
        },
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke2,
        },
    ];
    let client = client.mock_auths(&auth_binding);
    
    // Create both proposals
    client.create_proposal(&admin_id, &proposal1_dto);
    client.create_proposal(&admin_id, &proposal2_dto);
    
    // Verify both proposals were created
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 2);
    
    // Verify first proposal
    let proposal1 = proposals.get(0).unwrap();
    assert_eq!(proposal1.id, proposal1_dto.id);
    assert_eq!(proposal1.title, proposal1_dto.title);
    assert_eq!(proposal1.description, proposal1_dto.description);
    
    // Verify second proposal
    let proposal2 = proposals.get(1).unwrap();
    assert_eq!(proposal2.id, proposal2_dto.id);
    assert_eq!(proposal2.title, proposal2_dto.title);
    assert_eq!(proposal2.description, proposal2_dto.description);
}

#[test]
fn test_create_proposal_with_special_characters() {
    let env = Env::default();
    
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
    
    // Mock authentication for admin - based on Stellar documentation pattern
    let mock_invoke = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let auth_binding = [
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke,
        },
    ];
    let client = client.mock_auths(&auth_binding);
    
    client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
    
    let proposal = proposals.get(0).unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
}

#[test]
fn test_create_proposal_with_long_strings() {
    let env = Env::default();
    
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
    
    // Mock authentication for admin - based on Stellar documentation pattern
    let mock_invoke = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let auth_binding = [
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke,
        },
    ];
    let client = client.mock_auths(&auth_binding);
    
    client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
    
    let proposal = proposals.get(0).unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
}

#[test]
fn test_create_proposal_empty_storage() {
    let env = Env::default();
    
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
    
    // Mock authentication for admin - based on Stellar documentation pattern
    let mock_invoke = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let auth_binding = [
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke,
        },
    ];
    let client = client.mock_auths(&auth_binding);
    
    client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
}

#[test]
fn test_create_proposal_duplicate_ids() {
    let env = Env::default();
    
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
    
    // Mock authentication for admin - based on Stellar documentation pattern
    let mock_invoke1 = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal1_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let mock_invoke2 = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal2_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let auth_binding = [
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke1,
        },
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke2,
        },
    ];
    let client = client.mock_auths(&auth_binding);
    
    // Create both proposals
    client.create_proposal(&admin_id, &proposal1_dto);
    client.create_proposal(&admin_id, &proposal2_dto);
    
    // Verify both proposals were created (no duplicate checking in current implementation)
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 2);
    
    // Both proposals should have the same ID (this might be a bug in the current implementation)
    let proposal1 = proposals.get(0).unwrap();
    let proposal2 = proposals.get(1).unwrap();
    assert_eq!(proposal1.id, proposal2.id);
}

#[test]
fn test_create_proposal_vote_initialization() {
    let env = Env::default();
    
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
    
    // Mock authentication for admin - based on Stellar documentation pattern
    let mock_invoke = MockAuthInvoke {
        contract: &contract_id,
        fn_name: "create_proposal",
        args: (admin_id.clone(), proposal_dto.clone()).into_val(&env),
        sub_invokes: &[],
    };
    let auth_binding = [
        MockAuth {
            address: &admin_id,
            invoke: &mock_invoke,
        },
    ];
    let client = client.mock_auths(&auth_binding);
    
    client.create_proposal(&admin_id, &proposal_dto);
    
    // Verify proposal was created with empty vote lists
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
    
    let proposal = proposals.get(0).unwrap();
    assert_eq!(proposal.votes_in_favor.len(), 0);
    assert_eq!(proposal.votes_against.len(), 0);
}