use rand::Rng;

fn random_number() -> usize {
    let  number: usize= rand::thread_rng().gen_range(0..69);
    number
}
fn rand_char()-> char{
    let chars:&str  = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*()-_=+[{]};:',<.>/?";
    let chars_vec: Vec<char> = chars.chars().collect();
    let index = random_number();
    chars_vec[index]
}

fn taille() -> usize {
    let mut taille: usize = random_number();
    while taille < 12 || taille > 30 {
        taille = random_number();
    }
    taille
}

fn password () -> String {
    let mut password = String::new();
    for _ in 0..taille() {
        let rand_c = rand_char();
        password.push(rand_c);
    }
    password
}

fn main() {
    println!("Combien de mots de passe voulez-vous générer ?");
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).expect("Erreur de lecture");
    let count: usize = input.trim().parse().expect("Veuillez entrer un nombre valide");
	println!("\nGénération de {} mots de passe:\n", count);
    for _ in 0..count {
        let password = password();
        println!("Password: {}\n", password);
    }
}
