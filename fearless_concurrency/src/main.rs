use std::{
    thread,
    time::Duration,
    sync::{ mpsc, Mutex, Arc},
};

fn main() {
    //--> Uso de hilos para ejecutar codigo simultaneamente <<--- 
    //--> Crear un nuevo hilo con spawn <---------------------- 
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });

    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }


    //--> Uso de move cierres con hilos <---- 
    let v = vec![1, 2, 3];

    let handle_2 = thread::spawn(move || {
        println!("Here's a vector: {v:?}");
    });

    //--> Esperando a que finalicen todos los hilos <----- 
    handle.join().unwrap();

    //--> Transferencia de datos entre hilos mediante el paso de mensajes <---- 
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
    });

    let received = rx.recv().unwrap();
    println!("Got: {received}");

    //--> Transferencia de propiedad a traves de canales <---- 
    //--> Envio de multiples valores <---------------- 
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    for received in rx {
        println!("Got: {received}");
    }

    //---> Creacion de multiples productores <--------------------- 
    let (tx, rx) = mpsc::channel();

    let tx1 = tx.clone();
    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];

        for val in vals {
            tx1.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    thread::spawn(move || {
        let vals = vec![
            String::from("more"),
            String::from("messanges"),
            String::from("for"),
            String::from("you"),
        ];

        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });

    for received in rx {
        println!("Got: {received}");
    }


    //--> Concurencia de estado compartido <---------- 
    //--> Control de acceso mediante mutex <------- 
    //--> La API de Mutex<T> <------------------- 
    let m = Mutex::new(5);

    {
        let mut num = m.lock().unwrap();
        *num = 6;
    }

    println!("m = {m:?}");

    //--> Acceso compartido a Mutex<T> <---------- 
    //let counter = Mutex::new(0); --> Error;
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();

            *num += 1;
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());


    //--> Concurencia extensible con Sendy Sync <--- 

}
