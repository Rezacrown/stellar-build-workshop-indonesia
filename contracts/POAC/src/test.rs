#![cfg(test)]

use super::*;
use soroban_sdk::{Address, Env, String};

#[test]
fn test_attend_event() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id =
        Address::from_string(&String::from_str(&env, "00000000000000000000000000000001"));
    env.register_contract(&contract_id, AttendChainContract);

    let user1 = Address::from_string(&String::from_str(&env, "00000000000000000000000000000002"));

    let result = AttendChainContract::attend_event(env.clone(), user1.clone());
    assert_eq!(result, String::from_str(&env, "Attendance recorded"));
}

#[test]
fn test_duplicate_attendance() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id =
        Address::from_string(&String::from_str(&env, "00000000000000000000000000000001"));
    env.register_contract(&contract_id, AttendChainContract);

    let user1 = Address::from_string(&String::from_str(&env, "00000000000000000000000000000002"));

    AttendChainContract::attend_event(env.clone(), user1.clone());
    let result = AttendChainContract::attend_event(env.clone(), user1.clone());

    assert_eq!(result, String::from_str(&env, "Already attended"));
}

#[test]
fn test_get_attendees() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id =
        Address::from_string(&String::from_str(&env, "00000000000000000000000000000001"));
    env.register_contract(&contract_id, AttendChainContract);

    let user1 = Address::from_string(&String::from_str(&env, "00000000000000000000000000000002"));
    let user2 = Address::from_string(&String::from_str(&env, "00000000000000000000000000000003"));

    AttendChainContract::attend_event(env.clone(), user1);
    AttendChainContract::attend_event(env.clone(), user2);

    let attendees = AttendChainContract::get_attendees(env.clone());
    assert_eq!(attendees.len(), 2);
}

#[test]
fn test_get_attendee_count() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id =
        Address::from_string(&String::from_str(&env, "00000000000000000000000000000001"));
    env.register_contract(&contract_id, AttendChainContract);

    let user1 = Address::from_string(&String::from_str(&env, "00000000000000000000000000000002"));

    AttendChainContract::attend_event(env.clone(), user1);

    let count = AttendChainContract::get_attendee_count(env.clone());
    assert_eq!(count, 1);
}
