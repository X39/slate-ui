use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use proc_macro_crate::{crate_name, FoundCrate};
use quote::{quote, quote_spanned};
use std::collections::BTreeMap;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{
    parse_macro_input, parse_quote_spanned, Attribute, Data, DeriveInput, Error, Fields,
    GenericParam, LitStr, MacroDelimiter, Meta, Path, Result, Token,
};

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

#[derive(Clone, Copy)]
enum Role {
    Property,
    Command,
}

fn helpers(attrs: &[Attribute]) -> impl Iterator<Item = &Attribute> {
    attrs
        .iter()
        .filter(|attr| attr.path().is_ident("view_model"))
}

fn reject_misplaced_helpers(attrs: &[Attribute]) -> Result<()> {
    if let Some(helper) = helpers(attrs).next() {
        return Err(Error::new_spanned(
            helper,
            "put view_model on a named field",
        ));
    }
    Ok(())
}

fn parse_helper(helper: &Attribute) -> Result<(Role, Option<LitStr>)> {
    if !matches!(&helper.meta, Meta::List(list) if matches!(list.delimiter, MacroDelimiter::Paren(_)))
    {
        return Err(Error::new_spanned(
            helper,
            "expected #[view_model(property)] or #[view_model(command)]",
        ));
    }

    let mut role = None;
    let mut name = None;
    helper.parse_nested_meta(|meta| {
        if meta.path.is_ident("name") {
            if name.is_some() {
                return Err(meta.error("duplicate view_model name option"));
            }
            let value = meta
                .value()
                .and_then(|input| input.parse::<LitStr>())
                .map_err(|error| {
                    Error::new(error.span(), "expected name = \"an SXML member name\"")
                })?;
            if !meta.input.is_empty() && !meta.input.peek(Token![,]) {
                return Err(meta.error("expected a single string literal for view_model name"));
            }
            validate_name(&value)?;
            name = Some(value);
            return Ok(());
        }

        let next_role = if meta.path.is_ident("property") {
            Role::Property
        } else if meta.path.is_ident("command") {
            Role::Command
        } else {
            return Err(
                meta.error("unknown view_model option; expected property, command, or name")
            );
        };
        if !meta.input.is_empty() && !meta.input.peek(Token![,]) {
            return Err(meta.error("write the view_model role without a value or arguments"));
        }
        if role.replace(next_role).is_some() {
            return Err(meta.error("choose exactly one view_model role: property or command"));
        }
        Ok(())
    })?;

    role.map(|role| (role, name))
        .ok_or_else(|| Error::new_spanned(helper, "choose a view_model role: property or command"))
}

fn validate_name(name: &LitStr) -> Result<()> {
    let value = name.value();
    if value.is_empty()
        || value
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '{' | '}'))
    {
        return Err(Error::new(
            name.span(),
            "view_model name must be one nonempty SXML member token without whitespace or braces",
        ));
    }
    // Keep the accepted XML scalars in sync with the runtime SXML parser.
    if value.chars().any(|c| !matches!(c, '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}')) {
        return Err(Error::new(name.span(), "view_model name contains an illegal XML character"));
    }
    Ok(())
}

fn expand(input: DeriveInput, runtime: &Path) -> Result<TokenStream2> {
    let DeriveInput {
        attrs,
        ident,
        data,
        mut generics,
        ..
    } = input;
    reject_misplaced_helpers(&attrs)?;
    for param in &generics.params {
        reject_misplaced_helpers(match param {
            GenericParam::Lifetime(param) => &param.attrs,
            GenericParam::Type(param) => &param.attrs,
            GenericParam::Const(param) => &param.attrs,
        })?;
    }
    let fields = match &data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => Some(&fields.named),
            Fields::Unit => None,
            Fields::Unnamed(fields) => {
                return Err(Error::new_spanned(
                    fields,
                    "ViewModel requires named fields or a unit struct",
                ));
            }
        },
        Data::Enum(data) => {
            return Err(Error::new(
                data.enum_token.span,
                "derive ViewModel on a struct",
            ));
        }
        Data::Union(data) => {
            return Err(Error::new(
                data.union_token.span,
                "derive ViewModel on a struct",
            ));
        }
    };

    let mut names = BTreeMap::new();
    let mut arms = Vec::new();
    for field in fields.into_iter().flatten() {
        let mut field_helpers = helpers(&field.attrs);
        let Some(helper) = field_helpers.next() else {
            continue;
        };
        if let Some(repeated) = field_helpers.next() {
            return Err(Error::new_spanned(
                repeated,
                "use one view_model attribute per field",
            ));
        }
        let (role, name) = parse_helper(helper)?;
        let field_name = field.ident.as_ref().expect("named field");
        let key =
            name.unwrap_or_else(|| LitStr::new(&field_name.unraw().to_string(), field_name.span()));
        let text = key.value();
        if let Some(first) = names.insert(text.clone(), key.span()) {
            let mut error = Error::new(key.span(), format!("duplicate ViewModel name `{text}`"));
            error.combine(Error::new(first, "first exposed here"));
            return Err(error);
        }
        let field_type = &field.ty;
        let span = field_type.span();
        let (variant, conversion, method) = match role {
            Role::Property => (
                quote!(Property),
                quote_spanned!(span=> OwnedProperty),
                quote_spanned!(span=> owned_property),
            ),
            Role::Command => (
                quote!(Command),
                quote_spanned!(span=> OwnedCommand),
                quote_spanned!(span=> owned_command),
            ),
        };
        let conversion = quote!(#runtime::mvvm::#conversion);
        generics
            .make_where_clause()
            .predicates
            .push(parse_quote_spanned!(span=> #field_type: #conversion));
        arms.push(quote_spanned! {span=>
            #key => ::core::option::Option::Some(
                #runtime::Member::#variant(<#field_type as #conversion>::#method(&self.#field_name))
            ),
        });
    }

    let (impl_generics, ty_generics, where_clause) = generics.split_for_impl();
    let mut parameter = "__slate_ui_member_name".to_owned();
    while generics
        .const_params()
        .any(|param| param.ident == parameter.as_str())
    {
        parameter.push('_');
    }
    let parameter = syn::Ident::new(&parameter, Span::mixed_site());
    Ok(quote! {
        impl #impl_generics #runtime::ViewModel for #ident #ty_generics #where_clause {
            fn resolve(&self, #parameter: &::core::primitive::str)
                -> ::core::option::Option<#runtime::Member>
            {
                match #parameter {
                    #(#arms)*
                    _ => ::core::option::Option::None,
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rejection(source: &str) -> Error {
        let input = syn::parse_str(source).expect("fixture must be valid Rust syntax");
        expand(input, &syn::parse_quote!(::slate_ui)).expect_err("derive accepted invalid input")
    }

    #[test]
    fn reports_invalid_shapes_and_misplaced_helpers() {
        let cases = [
            (
                "struct Model(u32);",
                "requires named fields or a unit struct",
            ),
            ("enum Model { A }", "derive ViewModel on a struct"),
            ("union Model { value: u32 }", "derive ViewModel on a struct"),
            (
                "#[view_model(property)] struct Model;",
                "put view_model on a named field",
            ),
            (
                "struct Model<#[view_model(command)] T> { value: T }",
                "put view_model on a named field",
            ),
        ];
        for (source, message) in cases {
            let error = rejection(source);
            assert!(error.to_string().contains(message), "{}: {}", source, error);
        }
    }

    #[test]
    fn reports_invalid_helpers_and_names() {
        let cases = [
            (r#"#[view_model]"#, "expected #[view_model(property)]"),
            (
                r#"#[view_model[property]]"#,
                "expected #[view_model(property)]",
            ),
            (r#"#[view_model()]"#, "choose a view_model role"),
            (
                r#"#[view_model(name = "value")]"#,
                "choose a view_model role",
            ),
            (
                r#"#[view_model(property)] #[view_model(command)]"#,
                "one view_model attribute per field",
            ),
            (
                r#"#[view_model(property, property)]"#,
                "choose exactly one view_model role",
            ),
            (
                r#"#[view_model(property, command)]"#,
                "choose exactly one view_model role",
            ),
            (
                r#"#[view_model(property = true)]"#,
                "role without a value or arguments",
            ),
            (
                r#"#[view_model(command())]"#,
                "role without a value or arguments",
            ),
            (
                r#"#[view_model(property, other)]"#,
                "unknown view_model option",
            ),
            (
                r#"#[view_model(property, name = "a", name = "b")]"#,
                "duplicate view_model name",
            ),
            (r#"#[view_model(property, name)]"#, "expected name ="),
            (r#"#[view_model(property, name =)]"#, "expected name ="),
            (r#"#[view_model(command, name = 3)]"#, "expected name ="),
            (
                r#"#[view_model(command, name = "a" + "b")]"#,
                "single string literal",
            ),
            (
                r#"#[view_model(property, name = "")]"#,
                "one nonempty SXML member token",
            ),
            (
                r#"#[view_model(property, name = "a\u{2003}b")]"#,
                "without whitespace or braces",
            ),
            (
                r#"#[view_model(command, name = "a{")]"#,
                "without whitespace or braces",
            ),
            (
                r#"#[view_model(command, name = "a}")]"#,
                "without whitespace or braces",
            ),
            (
                r#"#[view_model(property, name = "a\u{0}b")]"#,
                "illegal XML character",
            ),
            (
                r#"#[view_model(property, name = "\u{fffe}")]"#,
                "illegal XML character",
            ),
        ];
        for (attribute, message) in cases {
            let error = rejection(&format!("struct Model {{ {attribute} value: u32 }}"));
            assert!(
                error.to_string().contains(message),
                "{}: {}",
                attribute,
                error
            );
        }
    }

    #[test]
    fn reports_duplicate_names_and_the_first_declaration() {
        for (first, second) in [
            (
                "#[view_model(property)] r#type: u32",
                r#"#[view_model(property, name = "type")] other: u32"#,
            ),
            (
                r#"#[view_model(property, name = "type")] one: u32"#,
                r#"#[view_model(property, name = "type")] two: u32"#,
            ),
            (
                "#[view_model(property)] r#type: u32",
                r#"#[view_model(command, name = "type")] other: fn()"#,
            ),
        ] {
            let source = format!("struct Model {{ {first}, {second} }}");
            let messages: Vec<_> = rejection(&source)
                .into_iter()
                .map(|error| error.to_string())
                .collect();
            assert_eq!(
                messages,
                ["duplicate ViewModel name `type`", "first exposed here"]
            );
        }
    }
}
