#![no_std]
use soroban_sdk::{contract, contractimpl, symbol_short, Address, Env, Map, String, Symbol, Vec};

mod modules;

use modules::vote_system_types::User;

use crate::modules::vote_system_types::{Proposal, ProposalDTO, UserRoles};

#[contract]
pub struct Contract;

#[contractimpl]
impl Contract {
    const USERS_KEY: Symbol = symbol_short!("USERS");
    const ADMINS_KEY: Symbol = symbol_short!("ADMINS");
    const PROPOSALS_KEY: Symbol = symbol_short!("PROPOSALS");

    pub fn __constructor(env: &Env, initial_owner_id: Address, initial_owner_name: String) {
        let mut admins: Map<Address, User> = env.storage().persistent().get(&Self::ADMINS_KEY).unwrap_or(Map::new(&env));
        let new_admin = User {
            id: initial_owner_id.clone(),
            name: initial_owner_name,
            role: UserRoles::Admin
        };
        admins.set(initial_owner_id.clone(), new_admin);
        env.storage().persistent().set(&Self::ADMINS_KEY, &admins);
    }

    // Helper function to check if admin exists
    pub fn admin_exists(env: Env, address: Address) -> bool {
        let admins: Map<Address, User> = env.storage().persistent().get(&Self::ADMINS_KEY).unwrap_or(Map::new(&env));
        admins.contains_key(address)
    }

    // Helper function to evaluate if the given user is admin
    pub fn is_admin(env: Env, address: Address) -> bool {
        Self::admin_exists(env, address)
    }

    // Helper function to check if user exists
    pub fn user_exists(env: Env, address: Address) -> bool {
        let users: Map<Address, User> = env.storage().persistent().get(&Self::USERS_KEY).unwrap_or(Map::new(&env));
        users.contains_key(address)
    }

    pub fn create_user(env: Env, id: Address, name: String) -> Option<User> {
        if name == String::from_str(&env, "") {
            return None;
        }

        let mut users: Map<Address, User> = env.storage().persistent().get(&Self::USERS_KEY).unwrap_or(Map::new(&env));
        
        // if the address is currently associated with an existing user return none
        if users.contains_key(id.clone()) {
            return None; // User already exists
        }

        // Create the user
        let new_user = User {
            id: id.clone(),
            name,
            role: UserRoles::User
        };

        users.set(id.clone(), new_user.clone());

        // Update users
        env.storage().persistent().set(&Self::USERS_KEY, &users);
        return Some(new_user);
    }

    pub fn create_proposal(env: Env, user_id: Address, proposal_to_create: ProposalDTO) -> Option<Proposal> {
        // Look for the address in the admin storage
        let admins: Map<Address, User> = env.storage().persistent().get(&Self::ADMINS_KEY).unwrap_or(Map::new(&env));
        
        if !admins.contains_key(user_id.clone()) {
            return None; // User is not admin
        }
        // ask for authorization
        user_id.require_auth();

        // Get proposals
        let mut proposals: Vec<Proposal> = env.storage().persistent().get(&Self::PROPOSALS_KEY).unwrap_or(Vec::new(&env));
        
        // Check for duplicate ID
        for proposal in proposals.iter() {
            if proposal.id == proposal_to_create.id {
                return None; // Proposal with this ID already exists
            }
        }
        
        // Create proposal
        let new_proposal = Proposal {
            id: proposal_to_create.id,
            description: proposal_to_create.description,
            title: proposal_to_create.title,
            votes_against: Vec::new(&env),
            votes_in_favor: Vec::new(&env)
        };
        
        proposals.push_back(new_proposal.clone());
        env.storage().persistent().set(&Self::PROPOSALS_KEY, &proposals);
        
        Some(new_proposal)
    }

    // Helper function to get all proposals (for testing)
    pub fn get_all_proposals(env: Env) -> Vec<Proposal> {
        env.storage().persistent().get(&Self::PROPOSALS_KEY).unwrap_or(Vec::new(&env))
    }

    
}

mod test;
