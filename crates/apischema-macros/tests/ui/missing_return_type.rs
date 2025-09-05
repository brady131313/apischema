use apischema_macros::apischema;

#[apischema]
fn handler_without_return() {
    // This should fail to compile because there's no return type
}

fn main() {}