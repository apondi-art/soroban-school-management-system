use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SchoolError {
    /// Payment amount must be greater than zero
    InvalidPayment = 1,
    /// No student found with the given ID
    StudentMissing = 2,
    /// Caller is not authorized to perform this action
    AccessDenied = 3,
}
