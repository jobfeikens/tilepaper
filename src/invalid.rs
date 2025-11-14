pub trait InvalidValue {

    fn invalid() -> Self;
}

impl InvalidValue for u8 {
    fn invalid() -> Self {
        9
    }
}
