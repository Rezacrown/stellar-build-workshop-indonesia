#![no_std]
use soroban_sdk::{
    contract, contractimpl, contracttype, symbol_short, Address, Env, String, Symbol, Vec,
};

const ATTENDEES_KEY: Symbol = symbol_short!("ATTENDEES");

#[contract]
pub struct AttendChainContract;

#[contractimpl]
impl AttendChainContract {
    pub fn attend_event(env: Env, caller: Address) -> String {
        caller.require_auth();

        let mut attendees: Vec<Address> = env
            .storage()
            .instance()
            .get(&ATTENDEES_KEY)
            .unwrap_or(Vec::new(&env));

        for i in 0..attendees.len() {
            if attendees.get(i).unwrap() == caller {
                return String::from_str(&env, "Already attended");
            }
        }

        attendees.push_back(caller);

        env.storage().instance().set(&ATTENDEES_KEY, &attendees);

        String::from_str(&env, "Attendance recorded")
    }

    pub fn get_attendees(env: Env) -> Vec<Address> {
        env.storage()
            .instance()
            .get(&ATTENDEES_KEY)
            .unwrap_or(Vec::new(&env))
    }

    pub fn get_attendee_count(env: Env) -> u32 {
        let attendees: Vec<Address> = env
            .storage()
            .instance()
            .get(&ATTENDEES_KEY)
            .unwrap_or(Vec::new(&env));

        attendees.len()
    }
}

mod test;
