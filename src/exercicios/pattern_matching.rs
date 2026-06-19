enum Semafaro {
    Verde,
    Amarelo,
    Vermelho,
}

fn acao(semafaro: Semafaro) {
    match semafaro {
        Semafaro::Verde => println!("Siga"),
        Semafaro::Amarelo => println!("Atenção"),
        Semafaro::Vermelho => println!("Pare"),
    }
}

pub fn rust_exemplo_15_pattern_matching() {
    acao(Semafaro::Verde);
    acao(Semafaro::Amarelo);
    acao(Semafaro::Vermelho);
}