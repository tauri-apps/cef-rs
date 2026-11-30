use quote::{quote, ToTokens};
use std::{
    fmt::{self, Display, Formatter},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

pub fn generate_bindings(source_path: &Path) -> crate::Result<PathBuf> {
    let bindings = crate::read_bindings(source_path)?;
    let parsed = syn::parse_file(&bindings)?;
    let parse_tree = ParseTree::from(&parsed);

    let mut out_file = crate::dirs::get_out_dir();
    out_file.push("loader.rs");
    let mut bindings = fs::File::create(&out_file)?;
    write!(bindings, "{parse_tree}")?;
    format_bindings(&out_file)?;

    Ok(out_file)
}

#[derive(Default)]
struct ParseTree<'a> {
    functions: Vec<&'a syn::ForeignItemFn>,
}

impl ParseTree<'_> {
    pub fn write_prelude(&self, f: &mut Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            r#"#![allow(
    non_snake_case,
    clippy::missing_safety_doc,
    clippy::too_many_arguments
)]
// The functions below shadow the linked functions of the same name.
pub use crate::bindings::*;
"#
        )
    }

    pub fn write_table(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let fields = self.functions.iter().map(|function| {
            let syn::Signature {
                ident,
                inputs,
                output,
                ..
            } = &function.sig;
            quote! {
                pub #ident: unsafe extern "C" fn(#inputs) #output,
            }
        });
        let symbols = self.functions.iter().map(|function| {
            let ident = &function.sig.ident;
            let name = format!("{ident}\0");
            quote! {
                #ident: super::function(library, #name)?,
            }
        });

        let table = quote! {
            pub(crate) struct Functions {
                #(#fields)*
            }

            impl Functions {
                pub(crate) unsafe fn load(
                    library: &::libloading::Library,
                ) -> Result<Self, super::LoadError> {
                    Ok(Self {
                        #(#symbols)*
                    })
                }
            }
        }
        .to_string();
        writeln!(f, "{table}")
    }

    pub fn write_functions(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for function in &self.functions {
            let syn::Signature {
                ident,
                inputs,
                output,
                ..
            } = &function.sig;
            let docs = function
                .attrs
                .iter()
                .filter(|attr| attr.path().is_ident("doc"));
            let args = inputs.iter().map(|arg| match arg {
                syn::FnArg::Receiver(_) => {
                    unreachable!("unexpected function receiver")
                }
                syn::FnArg::Typed(syn::PatType { pat, .. }) => pat.to_token_stream(),
            });

            let function = quote! {
                #(#docs)*
                #[inline]
                pub unsafe extern "C" fn #ident(#inputs) #output {
                    (super::functions().#ident)(#(#args),*)
                }
            }
            .to_string();
            writeln!(f, "{function}")?;
        }
        Ok(())
    }
}

impl Display for ParseTree<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.write_prelude(f)?;
        self.write_table(f)?;
        self.write_functions(f)
    }
}

impl<'a> From<&'a syn::File> for ParseTree<'a> {
    fn from(value: &'a syn::File) -> Self {
        Self {
            functions: value
                .items
                .iter()
                .filter_map(|item| match item {
                    syn::Item::ForeignMod(syn::ItemForeignMod {
                        unsafety: Some(_),
                        abi:
                            syn::Abi {
                                name: Some(abi), ..
                            },
                        items,
                        ..
                    }) if abi.value() == "C" => Some(items),
                    _ => None,
                })
                .flat_map(|items| {
                    items.iter().filter_map(|item| match item {
                        syn::ForeignItem::Fn(function) => Some(function),
                        _ => None,
                    })
                })
                .collect(),
        }
    }
}

fn format_bindings(source_path: &Path) -> crate::Result<()> {
    let mut cmd = Command::new(env!("CARGO"));
    cmd.args(["fmt", "--", &source_path.display().to_string()]);
    cmd.output()?;
    Ok(())
}
