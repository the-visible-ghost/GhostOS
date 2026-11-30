use alloc::{rc::Rc, string::String};

pub enum Object {
    Null,
    Boolean(bool),
    String(String),
    BuiltinFn(),
}

pub type ObjectRef = Rc<Object>;

impl Object {
    #[inline]
    pub fn add(&self, other: ObjectRef) -> ObjectRef {
        core::todo!()
    }

    #[inline]
    pub fn subtract(&self, other: ObjectRef) -> ObjectRef {
        core::todo!()
    }

    #[inline]
    pub fn call(&self) -> ObjectRef {
        core::todo!()
    }

    #[inline]
    pub fn negate(&self) -> ObjectRef {
        core::todo!()
    }

    #[inline]
    pub fn not(&self) -> ObjectRef {
        core::todo!()
    }

    #[inline]
    pub fn bw_not(&self) -> ObjectRef {
        core::todo!()
    }
}
