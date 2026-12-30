use std::{io::{self, Write}};
fn main() {
    limpa_tela();
    // Tela inicial do jogo
    exibir_titulo("BlackJack no Rust");
    pausa();
    limpa_tela();

    let mut fichas_user: u32 = 500;
    let mut fichas_dealer: u32 = 1500;
    
    '_repeticao_do_games: loop {
        //Contabiliza as fichas do user
        const APOSTA_MINIMA: u32 = 10;
        let mut aposta_atual: u32 = 0; // Variável para armazenar a aposta atual do jogador

        // Menu de inicio do jogo
        'menu_prinicpal: loop {
            let escolha = menu_inicio();
            match escolha {
                1 => {
                    '_menu_apostas: loop {
                        limpa_tela();
                        exibir_titulo("Fichas");
                        println!();
                        println!("Suas Fichas: {}", fichas_user);
                        println!("Fichas do Dealer: {}", fichas_dealer);
                        println!("aposta atual: {}", aposta_atual);
                        
                        let escolha_aposta = menu_apostas();
                        let valor = match escolha_aposta {
                            1 => 10, //10 fichas
                            2 => 20, //20 fichas
                            3 => 50, //50 fichas
                            4 => 100, //100 fichas
                            5 => { // Continuar para o jogo
                                if aposta_atual < 10  {
                                    limpa_tela();
                                    println!("Aposta minima deve ser {}, por favor valores acima disto.", APOSTA_MINIMA);
                                    aposta_atual = 0;
                                    pausa();
                                    continue;
                                } else if aposta_atual > fichas_user {
                                    limpa_tela();
                                    println!("Você possui apenas {} fichas, por favor escolha um valor menor", fichas_user);
                                    aposta_atual = 0;
                                    pausa();
                                    continue;
                                } else if aposta_atual > fichas_dealer {
                                    limpa_tela();
                                    println!("O dealer possui apenas {} fichas, ele não pode pagar", fichas_dealer);
                                    aposta_atual = 0;
                                    pausa();
                                    continue;
                                } else {                                
                                    limpa_tela();
                                    println!("Indo ao Jogo...");
                                    pausa();
                                    break 'menu_prinicpal;
                                }
                            }
                            6 => {
                                limpa_tela();
                                println!("Cancelando a aposta...");
                                aposta_atual = 0;
                                pausa();
                                continue;
                            }
                            7 => {
                                limpa_tela();
                                println!("Voltando ao menu inicial..."); 
                                aposta_atual = 0;
                                pausa();   
                                limpa_tela();
                                break;
                            }
                            _ => { //
                                println!("Opção inválida.");
                                0
                            }
                        };
                        aposta_atual += valor;
                    }
                }
                2 => { // Opção de mostrar as regras do jogo
                    mostrar_regras();
                    pausa();
                    limpa_tela();
                }
                3 => { // Opção de sair do jogo
                    limpa_tela();
                    println!("Saindo do jogo...");
                    return;
                }
                _ => { // Opção inválida(não funciona, mas é para garantir que o usuário não saia do loop)
                    println!("Opção inválida. Saindo do jogo...");
                    return;
                }
            }
        }

        limpa_tela();
        //As cartas do jogador / partida do jogador
        let mut jcarts = Vec::new();
        let mut total_cartas_player= 0;
        loop {
            let escolha: u32 = menu_partida();
            match escolha {
                1 => {
                    jcarts.push(buy()); //Compra cartas para o jogador
                }
                2 => { //dobro
                    jcarts.push(buy());
                    aposta_atual *= 2;
                    break;
                }
                3 => { //Stand
                    break; //Sai do loop e encerra a rodada
                }
                4 => { //split
                    print!("Em desenvolvimento");
                    pausa();
                }
                5 => { //Surrender
                    let divisao: char = '÷';
                    println!(
                        "Você se redeu! Sua aposta: {} {} 2 = {}",
                        aposta_atual,
                        divisao,
                        aposta_atual / 2
                    );
                    total_cartas_player = 22;
                    
                    exibir_titulo("Seção Fichas");
                    println!(
                        "\nSuas fichas: {} - {} = {}", 
                        fichas_user, 
                        aposta_atual / 2,
                        fichas_user - aposta_atual / 2
                    );
                    println!(
                        "Fichas do Dealer: {} + {} = {}", 
                        fichas_dealer, 
                        aposta_atual / 2,
                        fichas_dealer + aposta_atual / 2
                    );
                    fichas_user -= aposta_atual / 2;
                    fichas_dealer += aposta_atual / 2;
                    pausa();
                    break;
                },
                _ => {
                    print!("Opção inválida");
                    pausa();
                }
            }
            //Contabiliza o total de cartas do jogador
            total_cartas_player = 0;
            for carta in &jcarts{
                total_cartas_player += valor_carta_letra(*carta);
            }
            
            //Mostra a mão do jogador
            limpa_tela();
            exibir_titulo("Sua Mão");
            for mao_player in &jcarts{
                print!("{} ", cartas_letras(*mao_player));
            }
            println!();

            //Verifica se o jogador perdeu
            total_cartas_player = habilidade_do_as(total_cartas_player, &mut jcarts); // Confere se o player possui um ÁS


            if total_cartas_player > 21{ // Verificar se o player perdeu
                limpa_tela();
                println!("\nVocê perdeu! Total de cartas: {}", total_cartas_player);
                
                exibir_titulo("Sua Mão");
                for mao_player in &jcarts{
                    print!("{} ", cartas_letras(*mao_player));
                }
                println!();
                
                exibir_titulo("Seção Fichas");
                let pago = aposta_atual.min(fichas_user);
                println!(
                    "\nSuas fichas: {} - {} = {}", 
                    fichas_user, 
                    pago,
                    fichas_user - pago
                );
                println!(
                    "Fichas do Dealer: {} + {} = {}", 
                    fichas_dealer, 
                    pago,
                    fichas_user + pago
                );
                fichas_user -= pago;
                fichas_dealer += pago;
                
                pausa();
                break;
            }
        }
        if total_cartas_player <= 21{

            //Cartas do dealer / partida do dealer
            let mut dcarts = Vec::new();
            let mut total_cartas_dealer = 0;
            if total_cartas_player <= 21 {
                loop {
                    match total_cartas_dealer {
                            0..=16 => {
                                dcarts.push(buy()); //Compra cartas para o dealer
                            }
                            17..=21 => {
                            break; //Sai do loop e encerra a rodada
                        }
                        _ => { // Dealer perdeu Pq ele passou de 21
                            println!("\nVocê Ganhou! Total de cartas: {}\n", total_cartas_dealer);
                            let pago = aposta_atual.min(fichas_dealer);
                            exibir_titulo("Seção Fichas");
                            println!(
                                "\nSuas fichas: {} + {} = {}", 
                                fichas_user, 
                                pago,
                                fichas_user + pago
                            );
                            println!(
                                "Fichas do Dealer: {} - {} = {}", 
                                fichas_dealer, 
                                pago,
                                fichas_dealer - pago
                            );
                            fichas_user -= pago;
                            fichas_dealer += pago;
                            pausa();
                            break;
                        }
                    }                                                                       
                    //Contabiliza o total de cartas do dealer
                    total_cartas_dealer = 0;
                    for carta in &dcarts{
                        total_cartas_dealer += valor_carta_letra(*carta);
                    }
                    // Verifica se o dealer possui um ÁS e ajusta o valor da mão se necessário
                    total_cartas_dealer = habilidade_do_as(total_cartas_dealer, &mut dcarts);
                }   
            }

            // Interface final do jogo mostrando as cartas do dealer e do jogador

            limpa_tela();
        
            //As cartas do dealer
            exibir_titulo("Cartas do Dealer");
            println!("\nCartas do dealer: ");
            for carta in &dcarts{
                print!("{} ", cartas_letras(*carta));
            }
            println!();

            //As cartas do jogador
            exibir_titulo("Cartas do Jogador");
            println!("\nCartas do jogador: ");
            for carta in &jcarts{
                print!("{} ", cartas_letras(*carta));
            }
            println!();

            //Quem ganhou a partida
            exibir_titulo("Resutados");
            if total_cartas_dealer > 21 {
                println!("\nVocê Ganhou! Total de cartas: {}", total_cartas_dealer);
                let pago = aposta_atual.min(fichas_dealer);
                exibir_titulo("Seção Fichas");
                println!(
                    "\nSuas fichas: {} + {} = {}", 
                    fichas_user, 
                    pago,
                    fichas_user + pago
                );
                println!(
                    "Fichas do Dealer: {} - {} = {}", 
                    fichas_dealer, 
                    pago,
                    fichas_dealer - pago
                );
                fichas_user -= pago;
                fichas_dealer += pago;

            } else if total_cartas_player > total_cartas_dealer {
                println!("\nVocê ganhou! Total de cartas: {}", total_cartas_player);
                let pago = aposta_atual.min(fichas_dealer);
                exibir_titulo("Seção Fichas");
                println!(
                    "\nSuas fichas: {} + {} = {}", 
                    fichas_user, 
                    pago,
                    fichas_user + pago
                );
                println!(
                    "Fichas do Dealer: {} - {} = {}", 
                    fichas_dealer, 
                    pago,
                    fichas_dealer - pago
                );
                fichas_user -= pago;
                fichas_dealer += pago;

            } else if total_cartas_player < total_cartas_dealer {
                println!("\nO dealer ganhou! Total de cartas: {}", total_cartas_dealer);
                let pago = aposta_atual.min(fichas_user);
                exibir_titulo("Seção Fichas");
                println!(
                    "\nSuas fichas: {} - {} = {}", 
                    fichas_user, 
                    pago,
                    fichas_user - pago
                );
                println!(
                    "Fichas do Dealer: {} + {} = {}", 
                    fichas_dealer, 
                    pago,
                    fichas_dealer + pago
                );
                fichas_user -= pago;
                fichas_dealer += pago;

            } else {
                println!(
                    "\nEmpate! Total de cartas do jogador: {}, Total de cartas do dealer: {}",
                    total_cartas_player,
                    total_cartas_dealer
                );
            }
        }
        pausa();
        limpa_tela();
    }
}

fn buy() -> i32{
    rand::random_range(1..=13)
}

fn valor_carta_letra(carta: i32) -> i32 {
    match carta {
        12..=14 => 10, // Valete, Dama e Rei valem 10
        1 | 11 => 11, // Ás vale 11 / no momento
        _ => carta, // Outras cartas mantêm seu valor
    }
}

fn habilidade_do_as(total_cartas:i32, cartas: &mut Vec<i32>) -> i32{
    if total_cartas > 21 {
        for carta in cartas {
            if *carta == 11 { // Olha se tem o valor 11 na mão do jogador/dealer
                *carta = 1; // Converte o 11 por 1
                let total_cartas = total_cartas - 10; // Ajeita a mão do jogador/dealer para não perder a partida
                return total_cartas;
            }
        }
    }
    total_cartas
}

//Aparece apenas ao final do programa para o player
fn cartas_letras(carta: i32) -> String {
    match carta {
        1 | 11 => "A".to_string(),
        12 => "J".to_string(),
        13 => "Q".to_string(),
        14 => "K".to_string(),
        _ => carta.to_string(),
    }
}

fn pausa() {
    println!("\nPressione Enter para continuar...");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
}

fn exibir_titulo(texto: &str) {
    let linha = "-".repeat(15);
    println!("\n{} {} {}", linha, texto, linha);
}

fn menu_partida() -> u32{
    // Implementação da lógica do menu de opções
    exibir_titulo("Opções");
    println!();
    println!("1. Comprar carta");
    println!("2. Dobrar aposta");
    println!("3. Ficar");
    println!("4. Dividir cartas");
    println!("5. Desistir da rodada");

    //input do usuário
    print!("Escolha uma opção: ");
    io::stdout()
        .flush()
        .expect("Falha ao limpar o buffer de saída");

    let mut resposta = String::new();
    io::stdin()
        .read_line(&mut resposta)
        .expect("Falha ao ler a entrada");

    //Escolha da opção do usuário
    match resposta.trim() {
        "1" =>  1,
        "2" =>  2,
        "3" =>  3,
        "4" =>  4,
        "5" =>  5,
        _ => {
            println!("Opção inválida. Por favor, escolha uma opção válida.");
            menu_partida()
        }
    }
}

fn menu_inicio() -> u32{
    // Implementação da lógica do menu de opções
    exibir_titulo("Menu Inicial");
    println!();
    println!("1. Iniciar jogo");
    println!("2. Regras do jogo");
    println!("3. Sair do jogo");

    //input do usuário
    print!("\nEscolha uma opção: ");
    io::stdout()
        .flush()
        .expect("Falha ao limpar o buffer de saída");

    let mut resposta = String::new();
    io::stdin()
        .read_line(&mut resposta)
        .expect("Falha ao ler a entrada");

    //Escolha da opção do usuário
    match resposta.trim() {
        "1" =>  1,
        "2" =>  2,
        "3" =>  3,
        _ => {
            println!("Opção inválida. Por favor, escolha uma opção válida.");
            menu_inicio()
        }
    }
}

const REGRAS: &str = r#"
=== REGRAS DO BLACKJACK ===

- O objetivo é chegar o mais perto possível de 21 sem ultrapassar.
- Cartas numéricas valem o próprio valor.
- J, Q e K valem 10 pontos.
- O Ás vale 11 pontos (por enquanto).
- O dealer compra até ter pelo menos 17 pontos.
"#;

fn mostrar_regras() {
    limpa_tela();
    println!("{}", REGRAS);
}

fn limpa_tela() {
    clearscreen::clear().expect("Falha ao limpar a tela");
}

fn menu_apostas() -> u32{
    // Implementação da lógica do menu de opções
    exibir_titulo("Menu de Apostas");
    println!();
    println!("1. Apostar 10 fichas");
    println!("2. Apostar 20 fichas");
    println!("3. Apostar 50 fichas");
    println!("4. Apostar 100 fichas");
    println!("5. Continuar o jogo");
    println!("6. Cancelar a aposta");
    println!("7. Voltar ao menu inicial");


    //input do usuário
    print!("\nEscolha uma opção: ");
    io::stdout()
        .flush()
        .expect("Falha ao limpar o buffer de saída");

    let mut resposta = String::new();
    io::stdin()
        .read_line(&mut resposta)
        .expect("Falha ao ler a entrada");

    //Escolha da opção do usuário
    match resposta.trim() {
        "1" =>  1,
        "2" =>  2,
        "3" =>  3,
        "4" =>  4,
        "5" =>  5,
        "6" => 6,
        "7" => 7,
        _ => {
            println!("Opção inválida. Por favor, escolha uma opção válida.");
            0
        }
    }
}