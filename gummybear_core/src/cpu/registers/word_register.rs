pub trait WordRegister {
    fn new() -> Self;
}

macro_rules! impl_word_register {
    ($register:ty, $high:ident, $low:ident) => {
        impl WordRegister for $register {
            fn new() -> Self {
                Self { $high: 0, $low: 0 }
            }
        }

        impl From<u16> for $register {
            fn from(value: u16) -> Self {
                Self {
                    $high: (value >> 8) as u8,
                    $low: (value & 0xFF) as u8,
                }
            }
        }

        impl From<$register> for u16 {
            fn from(value: $register) -> Self {
                ((value.$high as u16) << 8) | (value.$low as u16)
            }
        }

        impl std::ops::AddAssign<u16> for $register {
            fn add_assign(&mut self, rhs: u16) {
                let result = u16::from(*self).wrapping_add(rhs);
                *self = <$register>::from(result);
            }
        }

        impl std::ops::SubAssign<u16> for $register {
            fn sub_assign(&mut self, rhs: u16) {
                let result = u16::from(*self).wrapping_sub(rhs);
                *self = <$register>::from(result);
            }
        }
    };
}

pub(crate) use impl_word_register;
