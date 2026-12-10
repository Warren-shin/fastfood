#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Serveur,
    Manager,
}

impl Role {
    pub fn libelle(self) -> &'static str {
        match self {
            Role::Serveur => "Serveur",
            Role::Manager => "Manager",
        }
    }
}

pub fn valider_identifiant(identifiant: &str) -> Result<(), String> {
    let id = identifiant.trim();
    if id.chars().count() < 3 {
        return Err("L'identifiant doit contenir au moins 3 caractères".to_string());
    }
    if !id.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return Err("L'identifiant ne peut contenir que des lettres, chiffres et _".to_string());
    }
    Ok(())
}

pub fn valider_mot_de_passe(mot_de_passe: &str, confirmation: &str) -> Result<(), String> {
    if mot_de_passe.chars().count() < 8 {
        return Err("Le mot de passe doit contenir au moins 8 caractères".to_string());
    }
    if !mot_de_passe.chars().any(|c| c.is_ascii_digit()) {
        return Err("Le mot de passe doit contenir au moins un chiffre".to_string());
    }
    if mot_de_passe != confirmation {
        return Err("Les deux mots de passe ne correspondent pas".to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiants() {
        assert!(valider_identifiant("warren_1").is_ok());
        assert!(valider_identifiant("ab").is_err());
        assert!(valider_identifiant("war ren").is_err());
    }

    #[test]
    fn mots_de_passe() {
        assert!(valider_mot_de_passe("motdepasse1", "motdepasse1").is_ok());
        assert!(valider_mot_de_passe("court1", "court1").is_err());
        assert!(valider_mot_de_passe("sansaucunchiffre", "sansaucunchiffre").is_err());
        assert!(valider_mot_de_passe("motdepasse1", "motdepasse2").is_err());
    }
}