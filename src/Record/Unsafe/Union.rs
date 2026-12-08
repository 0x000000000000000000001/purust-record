#[inline]
pub fn Record_Unsafe_Union_merge_now(
    first: crate::UnknownType,
    mut second: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(second, crate::Value::Thunk(_)) {
        second = second.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = second {
        let fields = perceus_ptr::PerceusPtr::make_mut(ptr);
        if !first.__purust_merge_into(fields) {
            panic!("Record.Unsafe.Union: expected record");
        }
        return second;
    }
    let mut fields = second
        .__purust_record_fields()
        .expect("Record.Unsafe.Union: expected record");
    if !first.__purust_merge_into(&mut fields) {
        panic!("Record.Unsafe.Union: expected record");
    }
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

pub fn Record_Unsafe_Union_unsafeUnionFn() -> crate::UnknownType {
    crate::Value::Func2(purust_core::Func2::Static(Record_Unsafe_Union_merge_now))
}
