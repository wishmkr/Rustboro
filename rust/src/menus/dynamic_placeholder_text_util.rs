use crate::ffi::StringCopy;

const PLACEHOLDER_COUNT: usize = 8;
const CHAR_DYNAMIC: u8 = 0xf7;
const EOS: u8 = 0xff;

unsafe extern "C" {}

#[cfg_attr(target_os = "none", unsafe(link_section = "ewram_data"))]
static STRING_POINTERS: crate::global::Global<[crate::global::Rom<u8>; PLACEHOLDER_COUNT]> =
    crate::global::Global::new([crate::global::Rom::NULL; PLACEHOLDER_COUNT]);

#[unsafe(no_mangle)]
pub fn DynamicPlaceholderTextUtil_Reset() {
    let base =
        crate::global::Loan::to(crate::gl!(&STRING_POINTERS)).cast::<crate::global::Rom<u8>>();
    let mut index = 0;
    while index < PLACEHOLDER_COUNT {
        {
            base.add(index).write(crate::global::Rom::NULL)
        };
        index += 1;
    }
}

#[unsafe(no_mangle)]
pub fn DynamicPlaceholderTextUtil_SetPlaceholderPtr(index: u8, value: crate::global::Rom<u8>) {
    if usize::from(index) < PLACEHOLDER_COUNT {
        crate::global::Loan::to(crate::gl!(&STRING_POINTERS))
            .cast::<crate::global::Rom<u8>>()
            .add(usize::from(index))
            .write(value);
    }
}

#[unsafe(no_mangle)]
pub fn DynamicPlaceholderTextUtil_ExpandPlaceholders<'a>(
    mut destination: crate::global::Link<u8>,
    mut source: crate::global::View<'a, u8>,
) -> crate::global::Loan<'a, u8> {
    while { source.get() } != EOS {
        if { source.get() } != CHAR_DYNAMIC {
            {
                *destination = source.get()
            };
            destination = destination.at(1);
            source = source.at(1);
        } else {
            source = source.at(1);
            let index = usize::from(source.get());
            let placeholder = {
                crate::global::Loan::to(crate::gl!(&STRING_POINTERS))
                    .cast::<crate::global::Rom<u8>>()
                    .add(index)
                    .read()
            };
            if !placeholder.is_null() {
                destination = {
                    StringCopy(destination, {
                        /* SAFETY: a local, which `StringCopy` doesn't keep. */
                        placeholder
                    })
                };
            }
            source = source.at(1);
        }
    }
    {
        *destination = EOS
    };
    destination
}

#[unsafe(no_mangle)]
pub fn DynamicPlaceholderTextUtil_GetPlaceholderPtr(index: u8) -> crate::global::Rom<u8> {
    crate::global::Loan::to(crate::gl!(&STRING_POINTERS))
        .cast::<crate::global::Rom<u8>>()
        .add(usize::from(index))
        .read()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reset_and_set_preserve_the_pointer_table_contract() {
        let text = [1_u8, 2, EOS];
        unsafe {
            DynamicPlaceholderTextUtil_Reset();
            assert!(DynamicPlaceholderTextUtil_GetPlaceholderPtr(3).is_null());
            DynamicPlaceholderTextUtil_SetPlaceholderPtr(3, {
                crate::global::Rom::new(text.as_ptr())
            });
            assert_eq!(DynamicPlaceholderTextUtil_GetPlaceholderPtr(3), {
                crate::global::Rom::new(text.as_ptr())
            });
            DynamicPlaceholderTextUtil_SetPlaceholderPtr(PLACEHOLDER_COUNT as u8, {
                crate::global::Rom::new(text.as_ptr())
            });
            assert!(DynamicPlaceholderTextUtil_GetPlaceholderPtr(0).is_null());
        }
    }
}
