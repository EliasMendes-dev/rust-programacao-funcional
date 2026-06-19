pub fn rust_exemplo_13_soma_recursiva() {
    fn soma_recursiva(n: i32) -> i32 {
        if n == 0 {
            0
        } else {
            n + soma_recursiva(n - 1)
        }
    }

    let n = 5;
    println!("A soma recursiva dos números até {} é: {}", n, soma_recursiva(n));
}

pub fn rust_exemplo_14_soma_loop() {
    fn soma_loop(n: i32) -> i32 {
        let mut soma = 0;

        for i in 1..=n {
            soma += i;
        }

        soma
    }

    let n = 5;
    println!("A soma com loop dos números até {} é: {}", n, soma_loop(n));
}