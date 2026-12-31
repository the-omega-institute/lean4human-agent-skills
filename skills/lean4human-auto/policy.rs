// limits: 2222
use vstd::prelude::*;

verus! {
/// Community operations in the order used by Auto's intake table.
/// The caller supplies the narrower request, permission and availability.
pub fn limit(operation: u8) -> (maximum: u8)
    ensures
        1 <= operation <= 4 ==> maximum == 2,
        operation == 0 || operation > 4 ==> maximum == 0,
{
    match operation {
        1..=4 => 2,
        _ => 0,
    }
}
}
