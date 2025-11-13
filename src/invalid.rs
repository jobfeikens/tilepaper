pub trait InvalidValue {
    const INVALID: Self;
}

impl InvalidValue for u8 {
    const INVALID: u8 = 9;
}
