pub fn rust_exemplo_7_calculo_salario_funcoes_internas() {
    let salario_bruto = 5000.0;

    fn calcular_salario_liquido(salario_bruto: f64) -> f64 {
        fn desconto_plano_saude(salario: f64) -> f64 {
            salario * 0.10
        }

        fn desconto_plano_dentario(salario: f64) -> f64 {
            salario * 0.05
        }

        fn desconto_vale_refeicao(salario: f64) -> f64 {
            salario * 0.03
        }

        let desconto_saude = desconto_plano_saude(salario_bruto);
        let desconto_dentario = desconto_plano_dentario(salario_bruto);
        let desconto_refeicao = desconto_vale_refeicao(salario_bruto);

        salario_bruto - desconto_saude - desconto_dentario - desconto_refeicao
    }

    let salario_liquido = calcular_salario_liquido(salario_bruto);
    println!("Salário líquido: {:.2}", salario_liquido);
}

pub fn rust_exemplo_8_calculo_salario_funcoes_separadas() {
    let salario_bruto = 5000.0;

    fn desconto_plano_saude(salario: f64) -> f64 {
        salario * 0.10
    }

    fn desconto_plano_dentario(salario: f64) -> f64 {
        salario * 0.05
    }

    fn desconto_vale_refeicao(salario: f64) -> f64 {
        salario * 0.03
    }

    fn calcular_salario_liquido(salario_bruto: f64) -> f64 {
        let desconto_saude = desconto_plano_saude(salario_bruto);
        let desconto_dentario = desconto_plano_dentario(salario_bruto);
        let desconto_refeicao = desconto_vale_refeicao(salario_bruto);

        salario_bruto - desconto_saude - desconto_dentario - desconto_refeicao
    }

    let salario_liquido = calcular_salario_liquido(salario_bruto);
    println!("Salário líquido: {:.2}", salario_liquido);
}

pub fn rust_exemplo_9_calculo_salario_com_closure() {
    let salario_bruto = 5000.0;

    let calcular_salario_liquido = |salario_bruto: f64| {
        let desconto_plano_saude = |salario: f64| salario * 0.10;
        let desconto_plano_dentario = |salario: f64| salario * 0.05;
        let desconto_vale_refeicao = |salario: f64| salario * 0.03;

        let desconto_saude = desconto_plano_saude(salario_bruto);
        let desconto_dentario = desconto_plano_dentario(salario_bruto);
        let desconto_refeicao = desconto_vale_refeicao(salario_bruto);

        salario_bruto - desconto_saude - desconto_dentario - desconto_refeicao
    };

    let salario_liquido = calcular_salario_liquido(salario_bruto);
    println!("Salário líquido: {:.2}", salario_liquido);
}

pub fn rust_exemplo_10_funcao_alta_ordem_closure() {
    let salario_bruto = 5000.0;

    fn aplicar_descontos(salario: f64, descontos: Vec<fn(f64) -> f64>) -> f64 {
        let total_descontos = descontos
            .iter()
            .fold(0.0, |valor_param, funcao_closure| valor_param + funcao_closure(salario));

        salario - total_descontos
    }

    let salario_liquido = aplicar_descontos(
        salario_bruto,
        vec![
            |salario: f64| salario * 0.10,
            |salario: f64| salario * 0.05,
            |salario: f64| salario * 0.03,
        ],
    );

    println!("Salário líquido: {:.2}", salario_liquido);
}

pub fn rust_exemplo_11_funcao_alta_ordem_funcoes() {
    let salario_bruto = 5000.0;

    fn desconto_plano_saude(salario: f64) -> f64 {
        salario * 0.10
    }

    fn desconto_plano_dentario(salario: f64) -> f64 {
        salario * 0.05
    }

    fn desconto_vale_refeicao(salario: f64) -> f64 {
        salario * 0.03
    }

    fn aplicar_descontos(salario: f64, descontos: Vec<fn(f64) -> f64>) -> f64 {
        let total_descontos = descontos
            .iter()
            .fold(0.0, |valor_param, funcao_closure| valor_param + funcao_closure(salario));

        salario - total_descontos
    }

    let salario_liquido = aplicar_descontos(
        salario_bruto,
        vec![
            desconto_plano_saude,
            desconto_plano_dentario,
            desconto_vale_refeicao,
        ],
    );

    println!("Salário líquido: {:.2}", salario_liquido);
}

pub fn rust_exemplo_12_calculadora_salario_struct() {
    struct CalculadoraSalario {
        salario_bruto: f64,
        total_descontos: f64,
    }

    impl CalculadoraSalario {
        fn new(salario_bruto: f64) -> Self {
            Self {
                salario_bruto,
                total_descontos: 0.0,
            }
        }

        fn desconto_plano_saude(mut self) -> Self {
            self.total_descontos += self.salario_bruto * 0.10;
            self
        }

        fn desconto_plano_dentario(mut self) -> Self {
            self.total_descontos += self.salario_bruto * 0.05;
            self
        }

        fn desconto_vale_refeicao(mut self) -> Self {
            self.total_descontos += self.salario_bruto * 0.03;
            self
        }

        fn valor(self) -> f64 {
            self.salario_bruto - self.total_descontos
        }
    }

    let salario_bruto = 5000.0;
    let salario_liquido = CalculadoraSalario::new(salario_bruto)
        .desconto_plano_saude()
        .desconto_plano_dentario()
        .desconto_vale_refeicao()
        .valor();

    println!("Salário líquido: {:.2}", salario_liquido);
}