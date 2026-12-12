//! Generates serde implementations for enums serialized the way
//! kotlinx.serialization does in the original GrIn project files.
//!
//! This mirrors the C# `KotlinxEnumConverter`: values are written as their
//! `EnumMember` name, and when read both the member name and the plain
//! variant name are accepted (the converter falls back to `Enum.Parse`).
//!
//! The generated impls use fully qualified `::serde` paths, so no imports
//! are needed at the call site.

macro_rules! kotlinx_enum {
    (
        $(#[$enum_meta:meta])*
        $vis:vis enum $name:ident {
            $(
                $(#[$variant_meta:meta])*
                $variant:ident = $member:literal ($variant_name:literal),
            )*
        }
    ) => {
        $(#[$enum_meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        $vis enum $name {
            $(
                $(#[$variant_meta])*
                $variant,
            )*
        }

        // The C# `default(T)` of an enum is its first declared member.
        impl ::core::default::Default for $name {
            fn default() -> Self {
                ($($name::$variant,)*).0
            }
        }

        impl ::serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: ::serde::Serializer,
            {
                let name = match self {
                    $($name::$variant => $member,)*
                };
                serializer.serialize_str(name)
            }
        }

        impl<'de> ::serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: ::serde::Deserializer<'de>,
            {
                use ::serde::de::Error;

                struct NameVisitor;

                impl<'de> ::serde::de::Visitor<'de> for NameVisitor {
                    type Value = $name;

                    fn expecting(
                        &self,
                        formatter: &mut ::core::fmt::Formatter,
                    ) -> ::core::fmt::Result {
                        formatter.write_str(concat!("a ", stringify!($name), " name"))
                    }

                    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
                    where
                        E: Error,
                    {
                        // Both the EnumMember name and the plain variant
                        // name are accepted (the C# converter falls back to
                        // Enum.Parse); overlapping names are harmless here.
                        const CANDIDATES: &[(&str, $name)] = &[
                            $(($member, $name::$variant),)*
                            $(($variant_name, $name::$variant),)*
                        ];
                        CANDIDATES
                            .iter()
                            .find(|&&(candidate, _)| candidate == v)
                            .map(|&(_, variant)| variant)
                            .ok_or_else(|| E::unknown_variant(v, &[$($member,)*]))
                    }

                    fn visit_string<E>(self, v: ::std::string::String) -> Result<Self::Value, E>
                    where
                        E: Error,
                    {
                        self.visit_str(&v)
                    }
                }

                deserializer.deserialize_any(NameVisitor)
            }
        }
    };
}
