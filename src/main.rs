#[derive(Debug)]
struct Item {
    nombre: String,
    precio: u32,
}

#[derive(Debug)]
struct Inventario {
    propietario: String,
    items: Vec<Item>,
    oro: u32,
}

fn main() {
    let espada = Item {
        nombre: String::from("Espada de Hierro"),
        precio: 50,
    };
    let mut mi_inventario = Inventario {
        propietario: String::from("Farnaz Nrb"),
        items: vec![espada],
        oro: 100,
    };
    println!("{:?}", mi_inventario.items[0]);
    println!("{:#?}", mi_inventario);
}