enum  List {
    Cons(i32, Box<List>),
    Nil,
}

use crate::List::{Cons, Nil};

fn main() {
    //--> Utilizar Box<T> para apuntar a datos en el monton <--- 
    //--> Almacenamiento de datos en el monton <----- 
    let b = Box::new(5);
    println!("b = {b}");

    //---> Uso de Box para listas <--------
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
}
