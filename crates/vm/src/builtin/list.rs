#![allow(unused)]
use sexprs_data_structures as ds;
use sexprs_data_structures::{AsCell, Quotable, Value};
use sexprs_util::{try_result, dbg};
use unique_pointer::UniquePointer;

use crate::helpers::runtime_error;
use crate::{Context, Result};

pub fn list<'c>(vm: UniquePointer<Context<'c>>, list: Value<'c>) -> Result<Value<'c>> {
    dbg!(&list);
    Ok(ds::list(try_result!(vm.clone().eval(list))))
}

pub fn cons<'c>(vm: UniquePointer<Context<'c>>, list: Value<'c>) -> Result<Value<'c>> {
    dbg!(&list);
    let cell = ds::cons(
        try_result!(car(vm.clone(), list.clone())),
        &mut try_result!(cdr(vm.clone(), list.clone())).as_cell(),
    );
    Ok(if list.is_quoted() {
        Value::quoted_list(cell)
    } else {
        Value::list(cell)
    })
}
pub fn quote<'c>(
    _vm: UniquePointer<Context<'c>>,
    value: Value<'c>,
) -> Result<Value<'c>> {
    dbg!(&value);
    Ok(match &value {
        Value::List(_) => value.clone().quote(),
        Value::QuotedList(_) => value.clone().quote(),
        Value::Symbol(_) => value.clone().quote(),
        Value::QuotedSymbol(_) => value.clone().quote(),
        item =>
            return Err(runtime_error(
                format!("quote invoked with non-symbol and non-list: {:#?}", item),
                None,
            )),
    })
}
pub fn backquote<'c>(
    _vm: UniquePointer<Context<'c>>,
    list: Value<'c>,
) -> Result<Value<'c>> {
    dbg!(&list);
    Ok(list)
}

pub fn car<'c>(vm: UniquePointer<Context<'c>>, list: Value<'c>) -> Result<Value<'c>> {
    dbg!(&list);
    // let list = try_result!(vm.clone().eval(ds::append(list)));
    // let list = try_result!(vm.clone().eval(list));
    Ok(ds::car(&try_result!(append(vm, list))))
}

pub fn cdr<'c>(vm: UniquePointer<Context<'c>>, list: Value<'c>) -> Result<Value<'c>> {
    dbg!(&list);
    let result = try_result!(vm
        .clone()
        .eval(ds::cdr(&try_result!(append(vm, list)))));
    dbg!(&result);
    Ok(result)
}
pub fn append<'c>(
    vm: UniquePointer<Context<'c>>,
    list: Value<'c>,
) -> Result<Value<'c>> {
    dbg!(&list);
    let list = try_result!(vm.clone().eval(list));
    Ok(try_result!(vm.clone().eval(ds::append(list))))
}
