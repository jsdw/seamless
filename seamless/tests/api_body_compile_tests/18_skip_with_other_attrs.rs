#[seamless::ApiBody]
struct Foo {
    #[api_body(skip, optional)]
    bar: Option<usize>,
}

#[seamless::ApiBody]
struct Bar {
    #[api_body(skip, flatten)]
    lark: Foo,
}

fn main() {}
