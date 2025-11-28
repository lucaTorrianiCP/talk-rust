trait Descrivibile {
    fn descrivi(&self) -> String;
}

struct Cane {
    nome: String,
    eta: u32,
}

struct Macchina {
    marchio: String,
    colore: String,
}

impl Descrivibile for Cane {
    fn descrivi(&self) -> String {
        format!(
            "Sono un cane, mi chiamo {} e ho {} anni",
            self.nome, self.eta
        )
    }
}

impl Descrivibile for Macchina {
    fn descrivi(&self) -> String {
        format!("Sono una {} di colore {}", self.marchio, self.colore)
    }
}

fn stampa_descrizione(item: &impl Descrivibile) {
    println!("{}", item.descrivi());
}

pub fn i_traits() {
    let cane = Cane {
        nome: String::from("Pallino"),
        eta: 9,
    };

    let macchina = Macchina {
        marchio: String::from("Ferrari"),
        colore: String::from("Rosso"),
    };

    stampa_descrizione(&cane);
    stampa_descrizione(&macchina);
}
