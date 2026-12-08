#[inline]
pub fn Record_Builder_copyRecord(record: crate::UnknownType) -> crate::UnknownType {
    // Builder inserts must retain call order even when the generic carrier has
    // predeclared slots for those labels. Copy children shallowly into an ordered
    // dynamic record; subsequent updates retain COW isolation from the input.
    let fields = record.__purust_record_fields().expect("Expected record");
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

#[inline]
pub fn Record_Builder_unsafeInsert_str(
    key: &'static str,
    value: crate::UnknownType,
    mut record: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(record, crate::Value::Thunk(_)) {
        record = record.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = record {
        perceus_ptr::PerceusPtr::make_mut(ptr).insert_static(key, value);
        return record;
    }
    let mut fields = record
        .__purust_record_fields()
        .expect("Record.Builder.unsafeInsert: expected record");
    fields.insert_static(key, value);
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

#[inline]
pub fn Record_Builder_unsafeInsert(
    key: String,
    value: crate::UnknownType,
    mut record: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(record, crate::Value::Thunk(_)) {
        record = record.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = record {
        perceus_ptr::PerceusPtr::make_mut(ptr).insert(key, value);
        return record;
    }
    let mut fields = record
        .__purust_record_fields()
        .expect("Record.Builder.unsafeInsert: expected record");
    fields.insert(key, value);
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

#[inline]
pub fn Record_Builder_unsafeModify_inline<F: FnOnce(crate::UnknownType) -> crate::UnknownType>(
    key: &'static str,
    update: F,
    mut record: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(record, crate::Value::Thunk(_)) {
        record = record.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = record {
        if !perceus_ptr::PerceusPtr::make_mut(ptr).modify_in_place(key, update) {
            panic!("Record.Builder.unsafeModify: missing field");
        }
        return record;
    }
    let mut fields = record
        .__purust_record_fields()
        .expect("Record.Builder.unsafeModify: expected record");
    if !fields.modify_in_place(key, update) {
        panic!("Record.Builder.unsafeModify: missing field");
    }
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

#[inline]
pub fn Record_Builder_unsafeModify(
    key: String,
    update: purust_core::Func1<crate::UnknownType, crate::UnknownType>,
    mut record: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(record, crate::Value::Thunk(_)) {
        record = record.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = record {
        if !perceus_ptr::PerceusPtr::make_mut(ptr).modify_in_place(&key, |v| update(v)) {
            panic!("Record.Builder.unsafeModify: missing field");
        }
        return record;
    }
    let mut fields = record
        .__purust_record_fields()
        .expect("Record.Builder.unsafeModify: expected record");
    if !fields.modify_in_place(&key, |v| update(v)) {
        panic!("Record.Builder.unsafeModify: missing field");
    }
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

#[inline]
pub fn Record_Builder_unsafeDelete_str(
    key: &str,
    mut record: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(record, crate::Value::Thunk(_)) {
        record = record.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = record {
        perceus_ptr::PerceusPtr::make_mut(ptr).remove(key);
        return record;
    }
    let mut fields = record
        .__purust_record_fields()
        .expect("Record.Builder.unsafeDelete: expected record");
    fields.remove(key);
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

#[inline]
pub fn Record_Builder_unsafeDelete(key: String, record: crate::UnknownType) -> crate::UnknownType {
    Record_Builder_unsafeDelete_str(&key, record)
}

#[inline]
pub fn Record_Builder_unsafeRename_str(
    from: &str,
    to: &'static str,
    mut record: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(record, crate::Value::Thunk(_)) {
        record = record.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = record {
        let fields = perceus_ptr::PerceusPtr::make_mut(ptr);
        if let Some(value) = fields.remove(from) {
            fields.insert_static(to, value);
        }
        return record;
    }
    let mut fields = record
        .__purust_record_fields()
        .expect("Record.Builder.unsafeRename: expected record");
    if let Some(value) = fields.remove(from) {
        fields.insert_static(to, value);
    }
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}

#[inline]
pub fn Record_Builder_unsafeRename(
    from: String,
    to: String,
    mut record: crate::UnknownType,
) -> crate::UnknownType {
    if matches!(record, crate::Value::Thunk(_)) {
        record = record.resolve().clone();
    }
    if let crate::Value::DynamicRecord(ref mut ptr) = record {
        let fields = perceus_ptr::PerceusPtr::make_mut(ptr);
        if let Some(value) = fields.remove(&from) {
            fields.insert(to, value);
        }
        return record;
    }
    let mut fields = record
        .__purust_record_fields()
        .expect("Record.Builder.unsafeRename: expected record");
    if let Some(value) = fields.remove(&from) {
        fields.insert(to, value);
    }
    crate::Value::DynamicRecord(perceus_ptr::PerceusPtr::new(fields))
}
