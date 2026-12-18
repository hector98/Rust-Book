struct Point {
    x: i32,
    y: i32,
}

enum Color {
    Rgb(i32, i32, i32),
    Hsv(i32, i32, i32),
}

enum Message {
    Quit, 
    Move {x: i32, y: i32},
    Write(String),
    ChangeColor(Color),
}

fn main() {
    //--> if let Expresiones condicionales <--- 
    let favorite_color: Option<&str> = None;
    let is_tuesday = false;
    let age: Result<u8, _> = "34".parse();

    if let Some(color) = favorite_color {
        println!("Using your favorite color, {color}, as the background");
    } else if is_tuesday {
        println!("Thuesday is green day!");
    } else if let Ok(age) = age {
        if age > 30 {
            println!("Using purple as the background color");
        } else {
            println!("Using orange as the background color");
        }
    } else {
        println!("Using blue as the background color");
    }


    //--> while let bucles condicionales <-------------------- 
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for val in [1, 2, 3, 4] {
            tx.send(val).unwrap();
        }
    });

    while let Ok(value) = rx.recv() {
        println!("{value}");
    }


    //----> For bucle <---------------------------------------- 
    let v = vec!['a', 'b', 'c'];

    for (index, value) in v.iter().enumerate() {
        println!("{value} is at index {index}");
    }


    let point = (3, 5);
    print_coordinates(&point);


    ////////////////////////////////////////////////////////
    //---> Refutabilidad: Si un patron podria no coincidir <--- 

    //-> Error al intentar usar un valor refutable donde
    // deberia ir un valor irrefutable <------------- 
    //let Some(x) = some_option_value; -> Error

    //--> Correcion <------------------ 
    /*
    let Some(x) = some_option_value else {
        return;
    }; */


    //////////////////////////////////////////////////
    //--> Sintaxis de Patrones <------------------------ 
    //////////////////////////////////////////////////// 

    //-> Literales coincidentes <----------------- 
    let x = 1;

    match x {
        1 => println!("one"),
        2 => println!("two"),
        3 => println!("three"),
        _ => println!("amything"),
    }


    //--> Coincidencia de variables con nombre <------------- 
    let x = Some(5);
    let y = 10;

    match x {
        Some(50) => println!("Got 50"),
        Some(y) => println!("Matched, y = {y}"),
        _ => println!("Default case, x = {x:?}"),
    }

    println!("at the end: x = {x:?}, y = {y}");


    //--> Coincidencia de mutiples patrones <----- 
    let x = 1;

    match x {
        1 | 2 => println!("one or two"),
        3 => println!("three"),
        _ => println!("anything"),
    }

    
    //--> Rango de valores coincidentes con ..= <------- 
    let x = 5;
    match x {
        1..=5 => println!("one through five"),
        _ => println!("something else"),
    }
    
    //--> Rango de valores char <>------ 
    let x = 'c';

    match x {
        'a'..='j' => println!("early ASCII letter"),
        'k'..='z' => println!("late ASCCI letter"),
        _ => println!("something else"),
    }


    //--> Desestructuracion para romper valores <----- 
    //--> Estructuras <---------------------------- 
    let p = Point { x: 0, y: 7 };

    let Point { x: a, y: b } = p;
    assert_eq!(0, a);
    assert_eq!(7, b);

    let Point { x, y } = p;
    assert_eq!(0, x);
    assert_eq!(7, y);


    let p = Point { x: 0, y: 7 };

    match p {
        Point {x, y: 0} => println!("On the x axis at {y}"),
        Point {x: 0, y } => println!("On the y axis at {y}"),
        Point {x, y} => {
            println!("On neither axis: ({x}, {y})");
        }
    }


    //--> Estructuras anidadas y enumeraciones <-------- 
    //...

    foo(3, 4);


    //--> Partes de un valor con un _ anidado <----- 
    let mut setting_value = Some(5);
    let new_setting_value = Some(10);

    match (setting_value, new_setting_value) {
        (Some(_), Some(_)) => {
            println!("Can't overwrite an existing customized value");
        }
        _ => {
            setting_value = new_setting_value;
        }
    }

    println!("setting is {setting_value:?}");


    //--> Ignorar varios valores <------------------------- 
    let numbers = (2, 4, 8, 16, 32);

    match numbers {
        (first, _, third, _, fifth) => {
            println!("Some numbers: {first}, {third}, {fifth}");
        }
    }

    
    //---> Partes restantes de un valor con .. <------
    struct Point3d {
        x: i32, 
        y: i32,
        z: i32,
    }

    let origin = Point3d { x: 0, y: 0, z: 0 };

    match origin {
        Point3d {x, .. } => println!("x is {x}"),
    }


    let numbers = (2, 4, 8, 16, 32);

    match numbers{
        (first, .., last) => {
            println!("Some numbers: {first}, {last}");
        }
    }



    //--> Agregar condicionales con guardias de coincidencia <----- 
    let num = Some(4);

    match num {
        Some(x) if x % 2 == 0 => println!("The number {x} is even"),
        Some(x) => println!("The number {x} is odd"),
        None => (),
    }


    //--> Uso de @ enlaces <------------------------------ 
    enum Message {
        Hello { id: i32 },
    }

    let msg = Message::Hello { id: 5 };

    match msg {
        Message::Hello { id: id @ 3..=7 } => {
            println!("Found an id in range: {id}")
        }
        Message::Hello { id: 10..=12 } => {
            println!("Found an id in another range")
        }
        Message::Hello { id } => println!("Found some other id: {id}"),
    }

}



//--> Ignorar valores en un patron <------------------ 
//--> Un valor completo con _ <-------------- 
fn foo(_: i32, y: i32) {
    println!("This code only uses the y parameter: {y}");
}


//--> Parametros de funcion <---------------------- 
fn print_coordinates(&(x, y): &(i32, i32)) {
    println!("Current location: ({x}, {y})");
}
