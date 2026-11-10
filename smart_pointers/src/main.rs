use crate::List::{Cons, Nil};
use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::cell::RefCell;

enum  List {
    //Cons(i32, Box<List>),
    Cons(i32, Rc<List>),
    Nil,
}


//---> Definiendo nuestro propio puntero inteligente <---- 
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

struct CustomerSmartPointer {
    data: String,
}

impl Drop for CustomerSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomerSmartPointer with data '{}'!", self.data);
    }
}

//--> Creacion de una estructura de datos de arbol <---- 
#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}


fn main() {
    //--> Estructura de arbolo <------- 
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

    println!("leaf parent = {:?}", leaf.parent.borrow().upgrade());


    //--> Utilizar Box<T> para apuntar a datos en el monton <--- 
    //--> Almacenamiento de datos en el monton <----- 
    let b = Box::new(5);
    println!("b = {b}");

    //---> Uso de Box para listas <--------
    //let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));


    //--> Tratar los punteros inteligentes como referencias normales <---- 
    //--> Tras la referencia al valor <-------------- 
    let x = 5;
    let y = &x;

    assert_eq!(5, x);
    assert_eq!(5, *y);

    //---> Utilizando Box<T> como referencia <--------- 
    let x = 8;
    let y = Box::new(x);

    assert_eq!(8, x);
    assert_eq!(8, *y);

    let m = MyBox::new(String::from("Rust"));
    hello(&m);

    //--> Ejecutar codigo en la limpiza con el rasgo Drop <---- 
    let c = CustomerSmartPointer {
        data: String::from("my stuff"),
    };
    drop(c);

    let d = CustomerSmartPointer {
        data: String::from("Other stuff"),
    };

    println!("CustomerSmartPointrs created");

    //--> Rc<T> el puntero inteligente con contero de de referencias <--- 
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    let b = Cons(3, Rc::clone(&a));
    let c = Cons(4, Rc::clone(&a));

    //--> Clonacion para aumentar el numero de referencias <----- 
    let a = Rc::new(Cons(5, Rc::new(Cons(10, Rc::new(Nil)))));
    println!("count after creating a = {}", Rc::strong_count(&a));
    let b = Cons(3, Rc::clone(&a));
    println!("count after creating b = {}", Rc::strong_count(&a));

    {
        let c = Cons(4, Rc::clone(&a));
        println!("count after creating c = {}", Rc::strong_count(&a));
    }

    println!("count after c goes out of scope = {}", Rc::strong_count(&a));

    //--> Ref Cell<T> y el patron de mutabilidad interior <--- 


}


fn hello(name: &str){
    println!("Hello, {name}!");
}
