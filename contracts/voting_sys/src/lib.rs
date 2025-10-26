#![no_std]
use soroban_sdk::{contract, contractimpl, log, symbol_short, Address, Env, Map, String, Symbol, Vec};

mod modules;

use modules::vote_system_types::User;
use modules::vote_system_types::{ProposalCreatedEvent, VoteType};

use crate::modules::vote_system_types::{Proposal, ProposalDTO, UserRoles};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    const USERS_KEY: Symbol = symbol_short!("USERS");
    const ADMINS_KEY: Symbol = symbol_short!("ADMINS");
    const PROPOSALS_KEY: Symbol = symbol_short!("PROPOSALS");

    pub fn __constructor(env: &Env, initial_owner_id: Address, initial_owner_name: String) {
        let mut admins: Map<Address, User> = env
            .storage()
            .persistent()
            .get(&Self::ADMINS_KEY)
            .unwrap_or(Map::new(&env));
        let new_admin = User {
            id: initial_owner_id.clone(),
            name: initial_owner_name,
            role: UserRoles::Admin,
        };
        admins.set(initial_owner_id.clone(), new_admin);
        env.storage().persistent().set(&Self::ADMINS_KEY, &admins);
    }

    // Helper function to check if admin exists
    pub fn admin_exists(env: Env, address: Address) -> bool {
        let admins: Map<Address, User> = env
            .storage()
            .persistent()
            .get(&Self::ADMINS_KEY)
            .unwrap_or(Map::new(&env));
        admins.contains_key(address)
    }

    // Helper function to evaluate if the given user is admin
    pub fn is_admin(env: Env, address: Address) -> bool {
        Self::admin_exists(env, address)
    }

    // Helper function to check if user exists
    pub fn user_exists(env: Env, address: Address) -> bool {
        let users: Map<Address, User> = env
            .storage()
            .persistent()
            .get(&Self::USERS_KEY)
            .unwrap_or(Map::new(&env));
        users.contains_key(address)
    }

    pub fn create_user(env: Env, id: Address, name: String) -> Option<User> {
        if name == String::from_str(&env, "") {
            return None;
        }

        let mut users: Map<Address, User> = env
            .storage()
            .persistent()
            .get(&Self::USERS_KEY)
            .unwrap_or(Map::new(&env));

        // if the address is currently associated with an existing user return none
        if users.contains_key(id.clone()) {
            return None; // User already exists
        }

        // Create the user
        let new_user = User {
            id: id.clone(),
            name,
            role: UserRoles::User,
        };

        users.set(id.clone(), new_user.clone());

        // Update users
        env.storage().persistent().set(&Self::USERS_KEY, &users);
        return Some(new_user);
    }

    pub fn create_proposal(
        env: Env,
        user_id: Address,
        proposal_to_create: ProposalDTO,
    ) -> Option<Proposal> {
        // Look for the address in the admin storage
        let admins: Map<Address, User> = env
            .storage()
            .persistent()
            .get(&Self::ADMINS_KEY)
            .unwrap_or(Map::new(&env));

        if !admins.contains_key(user_id.clone()) {
            return None; // User is not admin
        }
        // ask for authorization
        user_id.require_auth();

        // Get proposals
        let mut proposals: Vec<Proposal> = env
            .storage()
            .persistent()
            .get(&Self::PROPOSALS_KEY)
            .unwrap_or(Vec::new(&env));

        // Check for duplicate ID
        for proposal in proposals.iter() {
            if proposal.id == proposal_to_create.id {
                return None; // Proposal with this ID already exists
            }
        }

        // Create proposal
        let new_proposal = Proposal {
            id: proposal_to_create.id.clone(),
            description: proposal_to_create.description,
            title: proposal_to_create.title.clone(),
            votes_against: Vec::new(&env),
            votes_in_favor: Vec::new(&env),
        };

        proposals.push_back(new_proposal.clone());
        env.storage()
            .persistent()
            .set(&Self::PROPOSALS_KEY, &proposals);

        ProposalCreatedEvent {
            proposal_id: proposal_to_create.id.clone(),
            title: proposal_to_create.title.clone(),
            created_by: user_id.clone()
        }.publish(&env);

        Some(new_proposal)
    }

    // Helper function to get all proposals (for testing)
    pub fn get_all_proposals(env: Env) -> Vec<Proposal> {
        env.storage()
            .persistent()
            .get(&Self::PROPOSALS_KEY)
            .unwrap_or(Vec::new(&env))
    }

    // Function for votes
    pub fn vote_for_proposal(
        env: Env,
        user_id: Address,
        proposal_id: String,
        intention_vote: VoteType,
    ) -> Option<Proposal> {
        // Authorize user first
        user_id.require_auth();

        // Get proposals (mutable)
        let mut proposals: Vec<Proposal> = env
            .storage()
            .persistent()
            .get(&Self::PROPOSALS_KEY)
            .unwrap_or(Vec::new(&env));

        // Find and update the proposal
        for i in 0..proposals.len() {
            if proposals.get(i).unwrap().id == proposal_id {
                // Found the proposal, now update it
                let mut proposal = proposals.get(i).unwrap();

                // Remove user from both vote lists first (to handle vote switching)
                proposal.votes_in_favor = Self::remove_user_from_votes(
                    &env,
                    proposal.votes_in_favor.clone(),
                    user_id.clone(),
                );
                proposal.votes_against = Self::remove_user_from_votes(
                    &env,
                    proposal.votes_against.clone(),
                    user_id.clone(),
                );

                // Add user to the appropriate vote list
                if intention_vote == VoteType::AGAINST {
                    proposal.votes_against.push_back(user_id);
                } else if intention_vote == VoteType::InFavor {
                    proposal.votes_in_favor.push_back(user_id);
                }

                // Update the proposal in the vector
                proposals.set(i, proposal.clone());

                // Save the updated proposals vector
                env.storage()
                    .persistent()
                    .set(&Self::PROPOSALS_KEY, &proposals);
                return Some(proposal);
            }
        }

        // Proposal not found
        None
    }

    // Helper function to remove a user from a vote vector
    fn remove_user_from_votes(env: &Env, votes: Vec<Address>, user_id: Address) -> Vec<Address> {
        let mut filtered_votes = Vec::new(&env);

        for i in 0..votes.len() {
            let voter = votes.get(i).unwrap();
            if voter != user_id {
                filtered_votes.push_back(voter);
            }
        }

        filtered_votes
    }

    // Get proposal by id
    pub fn get_proposal_by_id(env: Env, proposal_id: String) -> Option<Proposal> {
        let proposals: Vec<Proposal> = env
            .storage()
            .persistent()
            .get(&Self::PROPOSALS_KEY)
            .unwrap_or(Vec::new(&env));

        for proposal in proposals.iter() {
            if proposal_id == proposal.id {
                return Some(proposal);
            }
        }

        return None;
    }
}

mod test;
