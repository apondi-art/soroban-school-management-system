use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    /// Payment amount must be greater than zero
    BadAmount = 1,
    /// No learner found with the given ID
    NotFound = 2,
    /// Caller is not authorized to perform this action
    Forbidden = 3,
}
