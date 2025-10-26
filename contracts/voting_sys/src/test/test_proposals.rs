#![cfg(test)]

extern crate std;

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};
use crate::modules::vote_system_types::{ProposalDTO, VoteType};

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

#[test]
fn test_vote_for_proposal_success_in_favor() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create a user to vote
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Voter User"));
    
    // Vote in favor
    let vote_result = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote_result.is_some());
    
    let updated_proposal = vote_result.unwrap();
    assert_eq!(updated_proposal.votes_in_favor.len(), 1);
    assert_eq!(updated_proposal.votes_against.len(), 0);
    assert_eq!(updated_proposal.votes_in_favor.get(0).unwrap(), user_id);
}

#[test]
fn test_vote_for_proposal_success_against() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create a user to vote
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Voter User"));
    
    // Vote against
    let vote_result = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::AGAINST);
    assert!(vote_result.is_some());
    
    let updated_proposal = vote_result.unwrap();
    assert_eq!(updated_proposal.votes_in_favor.len(), 0);
    assert_eq!(updated_proposal.votes_against.len(), 1);
    assert_eq!(updated_proposal.votes_against.get(0).unwrap(), user_id);
}

#[test]
fn test_vote_for_proposal_multiple_voters() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create multiple users to vote
    let user1_id = Address::generate(&env);
    let user2_id = Address::generate(&env);
    let user3_id = Address::generate(&env);
    
    let _user1_result = client.create_user(&user1_id, &String::from_str(&env, "Voter 1"));
    let _user2_result = client.create_user(&user2_id, &String::from_str(&env, "Voter 2"));
    let _user3_result = client.create_user(&user3_id, &String::from_str(&env, "Voter 3"));
    
    // User 1 votes in favor
    let vote1_result = client.vote_for_proposal(&user1_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote1_result.is_some());
    
    // User 2 votes against
    let vote2_result = client.vote_for_proposal(&user2_id, &proposal_dto.id, &VoteType::AGAINST);
    assert!(vote2_result.is_some());
    
    // User 3 votes in favor
    let vote3_result = client.vote_for_proposal(&user3_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote3_result.is_some());
    
    // Check final state
    let final_proposal = vote3_result.unwrap();
    assert_eq!(final_proposal.votes_in_favor.len(), 2);
    assert_eq!(final_proposal.votes_against.len(), 1);
    
    // Verify specific voters
    assert_eq!(final_proposal.votes_in_favor.get(0).unwrap(), user1_id);
    assert_eq!(final_proposal.votes_in_favor.get(1).unwrap(), user3_id);
    assert_eq!(final_proposal.votes_against.get(0).unwrap(), user2_id);
}

#[test]
fn test_vote_for_proposal_not_found() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);
    
    // Create a user to vote
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Voter User"));
    
    // Try to vote on non-existent proposal
    let vote_result = client.vote_for_proposal(&user_id, &String::from_str(&env, "nonexistent_prop"), &VoteType::InFavor);
    assert!(vote_result.is_none());
}

#[test]
fn test_vote_for_proposal_persistence() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create a user to vote
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Voter User"));
    
    // Vote in favor
    let vote_result = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote_result.is_some());
    
    // Verify the vote was persisted by checking storage directly
    let proposals = client.get_all_proposals();
    assert_eq!(proposals.len(), 1);
    
    let stored_proposal = proposals.get(0).unwrap();
    assert_eq!(stored_proposal.votes_in_favor.len(), 1);
    assert_eq!(stored_proposal.votes_against.len(), 0);
    assert_eq!(stored_proposal.votes_in_favor.get(0).unwrap(), user_id);
}

#[test]
fn test_vote_for_proposal_no_duplicate_votes() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create a user to vote
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Voter User"));
    
    // Vote in favor first time
    let vote1_result = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote1_result.is_some());
    
    // Vote in favor second time (should not create duplicate)
    let vote2_result = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote2_result.is_some());
    
    // Check that user appears only once in votes_in_favor (no duplicates)
    let final_proposal = vote2_result.unwrap();
    assert_eq!(final_proposal.votes_in_favor.len(), 1);
    assert_eq!(final_proposal.votes_against.len(), 0);
    assert_eq!(final_proposal.votes_in_favor.get(0).unwrap(), user_id);
}

#[test]
fn test_vote_for_proposal_vote_switching() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create a user to vote
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Voter User"));
    
    // Vote against first
    let vote1_result = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::AGAINST);
    assert!(vote1_result.is_some());
    
    let proposal_after_against = vote1_result.unwrap();
    assert_eq!(proposal_after_against.votes_in_favor.len(), 0);
    assert_eq!(proposal_after_against.votes_against.len(), 1);
    assert_eq!(proposal_after_against.votes_against.get(0).unwrap(), user_id);
    
    // Switch to vote in favor (should remove from against and add to in favor)
    let vote2_result = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote2_result.is_some());
    
    let proposal_after_switch = vote2_result.unwrap();
    assert_eq!(proposal_after_switch.votes_in_favor.len(), 1);
    assert_eq!(proposal_after_switch.votes_against.len(), 0);
    assert_eq!(proposal_after_switch.votes_in_favor.get(0).unwrap(), user_id);
}

#[test]
fn test_vote_for_proposal_switch_back_and_forth() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create a user to vote
    let user_id = Address::generate(&env);
    let _user_result = client.create_user(&user_id, &String::from_str(&env, "Voter User"));
    
    // Vote in favor
    let vote1 = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote1.is_some());
    let proposal1 = vote1.unwrap();
    assert_eq!(proposal1.votes_in_favor.len(), 1);
    assert_eq!(proposal1.votes_against.len(), 0);
    
    // Switch to against
    let vote2 = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::AGAINST);
    assert!(vote2.is_some());
    let proposal2 = vote2.unwrap();
    assert_eq!(proposal2.votes_in_favor.len(), 0);
    assert_eq!(proposal2.votes_against.len(), 1);
    
    // Switch back to in favor
    let vote3 = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::InFavor);
    assert!(vote3.is_some());
    let proposal3 = vote3.unwrap();
    assert_eq!(proposal3.votes_in_favor.len(), 1);
    assert_eq!(proposal3.votes_against.len(), 0);
    
    // Switch to against again
    let vote4 = client.vote_for_proposal(&user_id, &proposal_dto.id, &VoteType::AGAINST);
    assert!(vote4.is_some());
    let proposal4 = vote4.unwrap();
    assert_eq!(proposal4.votes_in_favor.len(), 0);
    assert_eq!(proposal4.votes_against.len(), 1);
}

#[test]
fn test_vote_for_proposal_multiple_users_vote_switching() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create multiple users
    let user1_id = Address::generate(&env);
    let user2_id = Address::generate(&env);
    let user3_id = Address::generate(&env);
    
    let _user1_result = client.create_user(&user1_id, &String::from_str(&env, "Voter 1"));
    let _user2_result = client.create_user(&user2_id, &String::from_str(&env, "Voter 2"));
    let _user3_result = client.create_user(&user3_id, &String::from_str(&env, "Voter 3"));
    
    // All users vote in favor initially
    let _vote1 = client.vote_for_proposal(&user1_id, &proposal_dto.id, &VoteType::InFavor);
    let _vote2 = client.vote_for_proposal(&user2_id, &proposal_dto.id, &VoteType::InFavor);
    let _vote3 = client.vote_for_proposal(&user3_id, &proposal_dto.id, &VoteType::InFavor);
    
    // Check initial state: 3 in favor, 0 against
    let proposals = client.get_all_proposals();
    let proposal = proposals.get(0).unwrap();
    assert_eq!(proposal.votes_in_favor.len(), 3);
    assert_eq!(proposal.votes_against.len(), 0);
    
    // User 1 switches to against
    let _switch1 = client.vote_for_proposal(&user1_id, &proposal_dto.id, &VoteType::AGAINST);
    
    // User 2 switches to against
    let _switch2 = client.vote_for_proposal(&user2_id, &proposal_dto.id, &VoteType::AGAINST);
    
    // Check final state: 1 in favor (user3), 2 against (user1, user2)
    let proposals = client.get_all_proposals();
    let proposal = proposals.get(0).unwrap();
    assert_eq!(proposal.votes_in_favor.len(), 1);
    assert_eq!(proposal.votes_against.len(), 2);
    assert_eq!(proposal.votes_in_favor.get(0).unwrap(), user3_id);
    assert_eq!(proposal.votes_against.get(0).unwrap(), user1_id);
    assert_eq!(proposal.votes_against.get(1).unwrap(), user2_id);
}

#[test]
fn test_get_proposal_by_id_success() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Get proposal by ID
    let found_proposal = client.get_proposal_by_id(&proposal_dto.id);
    assert!(found_proposal.is_some());
    
    let proposal = found_proposal.unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.title, proposal_dto.title);
    assert_eq!(proposal.description, proposal_dto.description);
    assert_eq!(proposal.votes_in_favor.len(), 0);
    assert_eq!(proposal.votes_against.len(), 0);
}

#[test]
fn test_get_proposal_by_id_not_found() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Try to get non-existent proposal
    let found_proposal = client.get_proposal_by_id(&String::from_str(&env, "nonexistent_prop"));
    assert!(found_proposal.is_none());
}

#[test]
fn test_get_proposal_by_id_multiple_proposals() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create multiple proposals
    let proposal1_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "First Proposal"),
        description: String::from_str(&env, "This is the first proposal")
    };
    
    let proposal2_dto = ProposalDTO {
        id: String::from_str(&env, "prop_002"),
        title: String::from_str(&env, "Second Proposal"),
        description: String::from_str(&env, "This is the second proposal")
    };
    
    let proposal3_dto = ProposalDTO {
        id: String::from_str(&env, "prop_003"),
        title: String::from_str(&env, "Third Proposal"),
        description: String::from_str(&env, "This is the third proposal")
    };
    
    // Create all proposals
    let _create1 = client.create_proposal(&admin_id, &proposal1_dto);
    let _create2 = client.create_proposal(&admin_id, &proposal2_dto);
    let _create3 = client.create_proposal(&admin_id, &proposal3_dto);
    
    // Get each proposal by ID
    let found1 = client.get_proposal_by_id(&proposal1_dto.id);
    let found2 = client.get_proposal_by_id(&proposal2_dto.id);
    let found3 = client.get_proposal_by_id(&proposal3_dto.id);
    
    // Verify all proposals were found
    assert!(found1.is_some());
    assert!(found2.is_some());
    assert!(found3.is_some());
    
    // Verify correct proposals were returned
    let prop1 = found1.unwrap();
    let prop2 = found2.unwrap();
    let prop3 = found3.unwrap();
    
    assert_eq!(prop1.id, proposal1_dto.id);
    assert_eq!(prop1.title, proposal1_dto.title);
    assert_eq!(prop1.description, proposal1_dto.description);
    
    assert_eq!(prop2.id, proposal2_dto.id);
    assert_eq!(prop2.title, proposal2_dto.title);
    assert_eq!(prop2.description, proposal2_dto.description);
    
    assert_eq!(prop3.id, proposal3_dto.id);
    assert_eq!(prop3.title, proposal3_dto.title);
    assert_eq!(prop3.description, proposal3_dto.description);
}

#[test]
fn test_get_proposal_by_id_with_votes() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Create users to vote
    let user1_id = Address::generate(&env);
    let user2_id = Address::generate(&env);
    let user3_id = Address::generate(&env);
    
    let _user1_result = client.create_user(&user1_id, &String::from_str(&env, "Voter 1"));
    let _user2_result = client.create_user(&user2_id, &String::from_str(&env, "Voter 2"));
    let _user3_result = client.create_user(&user3_id, &String::from_str(&env, "Voter 3"));
    
    // Add votes
    let _vote1 = client.vote_for_proposal(&user1_id, &proposal_dto.id, &VoteType::InFavor);
    let _vote2 = client.vote_for_proposal(&user2_id, &proposal_dto.id, &VoteType::InFavor);
    let _vote3 = client.vote_for_proposal(&user3_id, &proposal_dto.id, &VoteType::AGAINST);
    
    // Get proposal by ID and verify votes are included
    let found_proposal = client.get_proposal_by_id(&proposal_dto.id);
    assert!(found_proposal.is_some());
    
    let proposal = found_proposal.unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
    assert_eq!(proposal.votes_in_favor.len(), 2);
    assert_eq!(proposal.votes_against.len(), 1);
    
    // Verify specific voters
    assert_eq!(proposal.votes_in_favor.get(0).unwrap(), user1_id);
    assert_eq!(proposal.votes_in_favor.get(1).unwrap(), user2_id);
    assert_eq!(proposal.votes_against.get(0).unwrap(), user3_id);
}

#[test]
fn test_get_proposal_by_id_case_sensitivity() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Create a proposal with specific case
    let proposal_dto = ProposalDTO {
        id: String::from_str(&env, "Prop_001"),
        title: String::from_str(&env, "Test Proposal"),
        description: String::from_str(&env, "This is a test proposal")
    };
    
    let create_result = client.create_proposal(&admin_id, &proposal_dto);
    assert!(create_result.is_some());
    
    // Try to get with different case (should fail)
    let found_proposal = client.get_proposal_by_id(&String::from_str(&env, "prop_001"));
    assert!(found_proposal.is_none());
    
    // Try to get with exact case (should succeed)
    let found_proposal_exact = client.get_proposal_by_id(&String::from_str(&env, "Prop_001"));
    assert!(found_proposal_exact.is_some());
    
    let proposal = found_proposal_exact.unwrap();
    assert_eq!(proposal.id, proposal_dto.id);
}

#[test]
fn test_get_proposal_by_id_empty_storage() {
    let env = Env::default();
    env.mock_all_auths();
    
    // Create admin using constructor
    let admin_id = Address::generate(&env);
    let admin_name = String::from_str(&env, "Admin User");
    
    // Register contract with admin (no proposals created)
    let contract_id = env.register(Contract, (admin_id.clone(), admin_name));
    let client = ContractClient::new(&env, &contract_id);

    // Try to get proposal from empty storage
    let found_proposal = client.get_proposal_by_id(&String::from_str(&env, "any_prop"));
    assert!(found_proposal.is_none());
}
