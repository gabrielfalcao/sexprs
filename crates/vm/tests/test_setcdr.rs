#![allow(unused)]
use k9::assert_equal;
use sexprs_data_structures::{list, Symbol, Value};
use sexprs_util::{dbg, step};
use sexprs_vm::{Result, VirtualMachine};

#[test]
fn test_crate_ring() -> Result<()> {
    let mut vm = VirtualMachine::new();
    vm.eval_string("(setq ring '(a b c))")?;
    let list = vm.eval_string("(cdr ring)")?;
    assert_equal!(list.to_string(), "(b c)");
    let list = vm.eval_string("(cdr (cdr ring))")?;
    assert_equal!(list.to_string(), "(c)");
    Ok(())
}
