use proc_macro::TokenStream;
use quote::quote;
use syn::{
    Data, DeriveInput, Error, Expr, Ident, Index, Member, Path, Token, Type, parse_macro_input,
    parse_quote, punctuated::Punctuated,
};

#[proc_macro_derive(Command, attributes(cn, sc, response, data_area, models, data))]
pub fn derive_command(input: TokenStream) -> TokenStream {
    expand(parse_macro_input!(input as DeriveInput))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    let name = &input.ident;
    let (mut cn, mut response) = (None::<Expr>, None::<Ident>);
    let mut sc: Expr = parse_quote!([]);
    let mut data_area: Type = parse_quote!(());
    let mut models: Vec<Path> = Vec::new();

    for attr in &input.attrs {
        if attr.path().is_ident("cn") {
            cn = Some(attr.parse_args()?);
        } else if attr.path().is_ident("sc") {
            sc = attr.parse_args()?;
        } else if attr.path().is_ident("response") {
            response = Some(attr.parse_args()?);
        } else if attr.path().is_ident("data_area") {
            data_area = attr.parse_args()?;
        } else if attr.path().is_ident("models") {
            models.extend(attr.parse_args_with(Punctuated::<Path, Token![,]>::parse_terminated)?);
        }
    }

    let missing = |what: &str| Error::new_spanned(name, format!("manca #[{what}]"));
    let cn = cn.ok_or_else(|| missing("cn(...)"))?;
    let response = response.ok_or_else(|| missing("response(...)"))?;

    // Campi marcati #[data], in ordine di dichiarazione
    let Data::Struct(data) = &input.data else {
        return Err(Error::new_spanned(name, "Command si deriva solo su struct"));
    };
    let mut fields = Vec::new();
    for (i, field) in data.fields.iter().enumerate() {
        if field.attrs.iter().any(|a| a.path().is_ident("data")) {
            fields.push(match &field.ident {
                Some(id) => Member::Named(id.clone()),
                None => Member::Unnamed(Index::from(i)),
            });
        }
    }

    let request_data = if fields.is_empty() {
        quote!(::core::option::Option::None)
    } else {
        quote!({
            let mut buf = ::std::vec::Vec::new();
            #( buf.extend_from_slice(&::ci_v::Format::encode(&self.#fields)); )*
            ::core::option::Option::Some(::ci_v::Bytes::from_iter(buf))
        })
    };

    // Senza models(...) l'impl è generico su tutti i modelli
    let mut generics = input.generics.clone();
    if models.is_empty() {
        generics.params.push(parse_quote!(__M: ::ci_v::Model));
        models.push(parse_quote!(__M));
    }
    let (impl_g, _, _) = generics.split_for_impl();
    let (_, ty_g, where_g) = input.generics.split_for_impl();

    Ok(quote! {#(
        impl #impl_g ::ci_v::Command<#models> for #name #ty_g #where_g {
            const Cn: u8 = #cn;
            const Sc: &'static [u8] = &#sc;
            const Response: ::ci_v::ResponseKind = ::ci_v::ResponseKind::#response;
            type ResponseDataArea = #data_area;

            fn response_data(&self, payload: &[u8]) -> ::core::result::Result<
                #data_area, <#data_area as ::ci_v::Format>::Error,
            > {
                ::ci_v::Reader::new(payload).read()
            }

            fn request_data(&self) -> ::core::option::Option<::ci_v::Bytes> {
                #request_data
            }
        }
    )*})
}
