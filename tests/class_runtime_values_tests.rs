use r_python::ir::ast::{ClassInstance, Expression};
use std::collections::HashMap;

#[test]
fn cloned_instance_values_share_field_storage() {
    let instance = ClassInstance::new(
        "Point".into(),
        HashMap::from([("x".into(), Expression::CInt(0))]),
    );
    let alias = instance.clone();

    alias
        .fields
        .borrow_mut()
        .insert("x".into(), Expression::CInt(3));

    assert!(instance.same_instance(&alias));
    assert_eq!(
        instance.fields.borrow().get("x"),
        Some(&Expression::CInt(3))
    );
    assert_eq!(
        Expression::ClassInstance(instance),
        Expression::ClassInstance(alias)
    );
}

#[test]
fn distinct_instances_with_equal_fields_have_distinct_identity() {
    let fields = HashMap::from([("x".into(), Expression::CInt(0))]);
    let first = ClassInstance::new("Point".into(), fields.clone());
    let second = ClassInstance::new("Point".into(), fields);

    assert!(!first.same_instance(&second));
    assert_ne!(
        Expression::ClassInstance(first),
        Expression::ClassInstance(second)
    );
}

#[test]
fn debug_output_is_finite_for_self_referential_instance() {
    let instance = ClassInstance::new("Node".into(), HashMap::new());
    instance
        .fields
        .borrow_mut()
        .insert("next".into(), Expression::ClassInstance(instance.clone()));

    let debug = format!("{instance:?}");
    assert!(debug.contains("Node"));
    assert!(debug.contains("next"));
    assert!(debug.len() < 200);
}
