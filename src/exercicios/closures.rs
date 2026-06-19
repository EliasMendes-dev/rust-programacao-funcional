pub fn rust_exemplo_3_closures() {
    let x = 4;

    let exemplo_closure = |parametro| parametro + x;
    println!("exemplo_closure: {}", exemplo_closure(6));

    let igual_a_x = |z| z == x;
    let y = 4;

    println!("O resultado da comparação é: {}", igual_a_x(y));
}

pub fn rust_exemplo_4_funcao_alta_ordem_closure() {
    fn soma(x: i32, y: i32) -> impl Fn(i32) -> i32 {
        let resultado = x + y;
        move |multiplicador| resultado * multiplicador
    }

    let resultado_soma = soma(5, 3);
    let resultado_final = resultado_soma(2);

    println!("Resultado da multiplicação: {}", resultado_final);
}

pub fn rust_exemplo_5_funcao_alta_ordem_box() {
    fn soma(x: i32, y: i32) -> impl Fn(i32) -> Box<dyn Fn(i32) -> i32> {
        let resultado = x + y;
        move |multiplicador| {
            let resultado_multiplicado = resultado * multiplicador;
            Box::new(move |sub| resultado_multiplicado - sub)
        }
    }

    let multiplica = soma(5, 3);
    let subtrai = multiplica(2);
    let resultado = subtrai(4);

    println!("O resultado é: {}", resultado);
}

pub fn rust_exemplo_6_cria_somador() {
    fn cria_somador(x: i32) -> Box<dyn Fn(i32) -> i32> {
        Box::new(move |y| x + y)
    }

    let somador_10 = cria_somador(10);
    println!("10 + 5 = {}", somador_10(5));
    println!("10 + 10 = {}", somador_10(10));
    println!("10 + 30 = {}", somador_10(30));
    println!("10 + 20 = {}", somador_10(20));
}