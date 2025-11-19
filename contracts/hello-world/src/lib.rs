#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, log, symbol_short, Address, Env, String, Symbol,
};

// Structure to store will information
#[contracttype]
#[derive(Clone)]
pub struct Will {
    pub creator: Address,
    pub beneficiary: Address,
    pub amount: i128,
    pub last_check_in: u64,
    pub inactivity_period: u64, // in seconds
    pub is_executed: bool,
}

// Storage key for will data
const WILL_DATA: Symbol = symbol_short!("WILL");

#[contract]
pub struct CryptoWillContract;

#[contractimpl]
impl CryptoWillContract {
    // Function to create a new will with beneficiary and inactivity period
    pub fn create_will(
        env: Env,
        creator: Address,
        beneficiary: Address,
        amount: i128,
        inactivity_period: u64,
    ) {
        // Verify creator authorization
        creator.require_auth();

        // Check if a will already exists
        let existing_will: Option<Will> = env.storage().instance().get(&WILL_DATA);

        if existing_will.is_some() {
            log!(&env, "Will already exists. Update it instead.");
            panic!("Will already exists!");
        }

        // Get current timestamp
        let current_time = env.ledger().timestamp();

        // Create new will
        let new_will = Will {
            creator: creator.clone(),
            beneficiary: beneficiary.clone(),
            amount,
            last_check_in: current_time,
            inactivity_period,
            is_executed: false,
        };

        // Store the will
        env.storage().instance().set(&WILL_DATA, &new_will);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(&env, "Will created successfully for amount: {}", amount);
    }

    // Function for creator to check-in and reset inactivity timer
    pub fn check_in(env: Env, creator: Address) {
        // Verify creator authorization
        creator.require_auth();

        let mut will: Will = env
            .storage()
            .instance()
            .get(&WILL_DATA)
            .expect("Will not found");

        // Verify the caller is the creator
        if will.creator != creator {
            panic!("Only creator can check-in");
        }

        // Verify will is not already executed
        if will.is_executed {
            panic!("Will already executed");
        }

        // Update last check-in time
        let current_time = env.ledger().timestamp();
        will.last_check_in = current_time;

        // Store updated will
        env.storage().instance().set(&WILL_DATA, &will);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(&env, "Check-in successful at timestamp: {}", current_time);
    }

    // Function to execute will if inactivity period has passed
    pub fn execute_will(env: Env, beneficiary: Address) {
        // Verify beneficiary authorization
        beneficiary.require_auth();

        let mut will: Will = env
            .storage()
            .instance()
            .get(&WILL_DATA)
            .expect("Will not found");

        // Verify the caller is the beneficiary
        if will.beneficiary != beneficiary {
            panic!("Only beneficiary can execute will");
        }

        // Verify will is not already executed
        if will.is_executed {
            panic!("Will already executed");
        }

        // Check if inactivity period has passed
        let current_time = env.ledger().timestamp();
        let time_elapsed = current_time - will.last_check_in;

        if time_elapsed < will.inactivity_period {
            log!(
                &env,
                "Inactivity period not yet passed. Time remaining: {}",
                will.inactivity_period - time_elapsed
            );
            panic!("Inactivity period not yet passed");
        }

        // Mark will as executed
        will.is_executed = true;

        // Store updated will
        env.storage().instance().set(&WILL_DATA, &will);
        env.storage().instance().extend_ttl(10000, 10000);

        log!(
            &env,
            "Will executed successfully. Amount {} transferred to beneficiary",
            will.amount
        );
    }

    // Function to view will details
    pub fn view_will(env: Env) -> Will {
        env.storage()
            .instance()
            .get(&WILL_DATA)
            .expect("Will not found")
    }
}
