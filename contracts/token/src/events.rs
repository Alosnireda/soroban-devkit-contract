//! Typed event emission helpers for the token contract.
//!
//! All event emission goes through this module.
//! Never call `env.events().publish()` directly in `lib.rs`.
//!
//! `Events::publish` is deprecated in favor of the `#[contractevent]` macro;
//! migrating would change the emitted topic/data shape, so it's deferred.

#![allow(deprecated)]

use soroban_sdk::{Address, Env, Symbol};

/// Internal helper for publishing contract events.
#[inline]
fn publish_event<T>(env: &Env, topics: T, data: impl soroban_sdk::IntoVal<Env, soroban_sdk::Val>)
where
    T: soroban_sdk::IntoVal<Env, soroban_sdk::Val>,
{
    env.events().publish(topics, data);
}

/// Emit a transfer event.
/// Topics: (transfer, from, to)
/// Data: amount
pub fn emit_transfer(env: &Env, from: &Address, to: &Address, amount: i128) {
    publish_event(
        env,
        (Symbol::new(env, "transfer"), from.clone(), to.clone()),
        amount,
    );
}

/// Emit a mint event.
/// Topics: (mint, to)
/// Data: amount
pub fn emit_mint(env: &Env, to: &Address, amount: i128) {
    publish_event(
        env,
        (Symbol::new(env, "mint"), to.clone()),
        amount,
    );
}

/// Emit an approval event.
/// Topics: (approve, from, spender)
/// Data: (amount, expiry)
pub fn emit_approve(
    env: &Env,
    from: &Address,
    spender: &Address,
    amount: i128,
    expiry: u32,
) {
    publish_event(
        env,
        (Symbol::new(env, "approve"), from.clone(), spender.clone()),
        (amount, expiry),
    );
}

/// Emit a burn event.
/// Topics: (burn, from)
/// Data: amount
pub fn emit_burn(env: &Env, from: &Address, amount: i128) {
    publish_event(
        env,
        (Symbol::new(env, "burn"), from.clone()),
        amount,
    );
}

/// Emit a clawback event.
/// Topics: (clawback, from)
/// Data: amount
pub fn emit_clawback(env: &Env, from: &Address, amount: i128) {
    publish_event(
        env,
        (Symbol::new(env, "clawback"), from.clone()),
        amount,
    );
}
