pub mod vote_system_types {
    use soroban_sdk::{contractevent, contracttype, Address, String, Vec};

    #[contracttype]
    #[derive(Clone, Debug, PartialEq)]
    pub enum UserRoles {
        Admin,
        User,
    }

    #[contracttype]
    #[derive(Debug, Clone, PartialEq)]
    pub enum VoteType {
        InFavor,
        AGAINST,
    }

    #[contracttype]
    #[derive(Clone, Debug, PartialEq)]
    pub struct User {
        pub id: Address,
        pub name: String,
        pub role: UserRoles,
    }

    #[contracttype]
    #[derive(Clone, Debug, PartialEq)]
    pub struct Proposal {
        pub id: String,
        pub title: String,
        pub description: String,
        pub votes_in_favor: Vec<Address>,
        pub votes_against: Vec<Address>,
    }

    #[contracttype]
    #[derive(Debug, Clone, PartialEq)]
    pub struct ProposalDTO {
        pub id: String,
        pub title: String,
        pub description: String,
    }

    #[contractevent(topics = ["PROPOSALS", "created"])]
    pub struct ProposalCreatedEvent {
        pub proposal_id: String,
        pub title: String,
        pub created_by: Address,
    }
}
