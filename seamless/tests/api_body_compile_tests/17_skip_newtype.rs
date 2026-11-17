#[seamless::ApiBody]
struct Foo(#[api_body(skip)] usize);

#[seamless::ApiBody]
enum Bar {
    A(#[api_body(skip)] Foo),
}

fn main() {}
