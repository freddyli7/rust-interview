trait Greeter {
    fn greet(&self) -> String;
}

struct English;
struct Spanish;

impl Greeter for English {
    fn greet(&self) -> String {
        "Hello".to_string()
    }
}

impl Greeter for Spanish {
    fn greet(&self) -> String {
        "Hola".to_string()
    }
}

// Static dispatch (generic): concrete type known at compile time
// compiler generates a separate version for each concrete type → faster, can inline, but more code size.
fn say_static<G: Greeter>(g: G) {
    println!("{}", g.greet());
}

// Dynamic dispatch (trait object): resolved at runtime
// compiler generates one shared version, method picked at runtime via vtable → a tiny runtime cost, but lets you store different types behind one interface (heterogeneous
// collections, plugins, etc.).
fn say_dynamic(g: &dyn Greeter) {
    println!("{}", g.greet());
}

fn main() {
    let en = English;
    let es = Spanish;

    say_static(en);
    say_static(es);
}

#[test]
fn test_static_dynamic_dispatch() {
    main()
}
