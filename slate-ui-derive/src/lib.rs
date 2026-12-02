use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use proc_macro_crate::{crate_name, FoundCrate};
use quote::quote;
use syn::{parse_macro_input, Data, DeriveInput, Error, Fields, LitStr, Path, Result};

#[proc_macro_derive(ViewModel, attributes(view_model))]
pub fn derive_view_model(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    runtime_path(input.ident.span())
        .and_then(|runtime| expand(input, &runtime))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn runtime_path(span: Span) -> Result<Path> {
    match crate_name("slate-ui").map_err(|error| {
        Error::new(
            span,
            format!("ViewModel derive could not locate slate-ui: {error}"),
        )
    })? {
        FoundCrate::Itself => Ok(syn::parse_quote!(::slate_ui)),
        FoundCrate::Name(name) => {
            let mut alias = syn::parse_str::<syn::Ident>(&name)
                .or_else(|_| syn::parse_str::<syn::Ident>(&format!("r#{name}")))
                .map_err(|_| {
                    Error::new(span, format!("invalid slate-ui dependency alias `{name}`"))
                })?;
            alias.set_span(span);
            Ok(syn::parse_quote!(::#alias))
        }
    }
}

fn expand(input: DeriveInput, runtime: &Path) -> Result<TokenStream2> {
    let name = &input.ident;
    let Data::Struct(data) = &input.data else {
        return Err(Error::new(
            name.span(),
            "ViewModel requires a named-field struct",
        ));
    };
    let Fields::Named(fields) = &data.fields else {
        return Err(Error::new(
            name.span(),
            "ViewModel requires a named-field struct",
        ));
    };
    if !input.generics.params.is_empty()
        || input
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("view_model"))
    {
        return Err(Error::new(
            name.span(),
            "ViewModel requires a non-generic struct with field-level helpers",
        ));
    }

    let mut arms = Vec::new();
    for field in &fields.named {
        let mut helpers = field
            .attrs
            .iter()
            .filter(|attr| attr.path().is_ident("view_model"));
        let Some(helper) = helpers.next() else {
            continue;
        };
        if let Some(repeated) = helpers.next() {
            return Err(Error::new_spanned(
                repeated,
                "use one view_model attribute per field",
            ));
        }
        let ident = field.ident.as_ref().expect("named field");
        let key = LitStr::new(&ident.to_string(), ident.span());
        let role = helper.parse_args::<syn::Ident>()?;
        let conversion = if role == "property" {
            quote!(#runtime::Member::Property(#runtime::mvvm::OwnedProperty::owned_property(&self.#ident)))
        } else if role == "command" {
            quote!(#runtime::Member::Command(#runtime::mvvm::OwnedCommand::owned_command(&self.#ident)))
        } else {
            return Err(Error::new(role.span(), "expected property or command"));
        };
        arms.push(quote!(#key => ::core::option::Option::Some(#conversion),));
    }

    Ok(quote! {
        impl #runtime::ViewModel for #name {
            fn resolve(&self, name: &str) -> ::core::option::Option<#runtime::Member> {
                match name {
                    #(#arms)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    })
}
