<div align="center">

# Generateur de mots de passe en Rust

Un generateur de mots de passe aleatoires en ligne de commande, ecrit en Rust. Il genere des mots de passe securises avec des majuscules, minuscules, chiffres et caracteres speciaux — sans aucune dependance tierce autre que `rand`.

![Rust](https://img.shields.io/badge/Rust-1.70+-DEA584?style=for-the-badge&logo=rust&logoColor=white)
![CLI](https://img.shields.io/badge/CLI-Tool-4EAA25?style=for-the-badge&logo=gnubash&logoColor=white)
![License](https://img.shields.io/badge/License-MIT-FFD60A?style=for-the-badge)

</div>

> **[Read in English](README.md)**

---

## Fonctionnalites

- Generation de mots de passe aleatoires entre 12 et 30 caracteres
- Utilisation de lettres majuscules, minuscules, chiffres et caracteres speciaux
- Possibilite de generer plusieurs mots de passe en une seule execution

## Comment ca marche

Le programme utilise la crate `rand` pour generer de l'aleatoire.

1. **Pool de caracteres** — Une chaine de 69 caracteres (A-Z, a-z, 0-9 et caracteres speciaux) est utilisee comme jeu de caracteres. Un index aleatoire est choisi pour selectionner chaque caractere.
2. **Longueur du mot de passe** — Une longueur aleatoire entre 12 et 30 est choisie pour chaque mot de passe, garantissant un niveau minimum de complexite.
3. **Generation** — Le programme demande a l'utilisateur combien de mots de passe generer, puis construit chacun en concatenant des caracteres aleatoires du pool jusqu'a atteindre la longueur choisie.

## Prerequis

- [Rust](https://www.rust-lang.org/tools/install)

## Utilisation

```bash
cargo run
```

Le programme vous demandera combien de mots de passe vous souhaitez generer.

## Exemple

```
Combien de mots de passe voulez-vous generer ?
3

Generation de 3 mots de passe:

Password: aB3$kL9@mNpQ!xR
Password: Zt7&wE2#jYhU=vC+nR
Password: Kd5^qS8*fXoI-bG(mW4
```
