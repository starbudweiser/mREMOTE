# mREMOTE : architecture

Version personnelle de RustDesk 1.5.5 (licence AGPL-3.0), pour le réseau de la maison et le VPN.
Statut : validé avec les écrans, chiffrement compris.

## Choix arrêtés

- Fork rebaptisé de RustDesk, design Socle standard, sans effets sHADEX.
- Mac, Windows, Linux, Android ; iPhone et iPad pour contrôler seulement.
- Aucun serveur. Connexion par adresse IP.
- Icône de barre de menus monochrome.
- Maquettes : `maquettes/maquettes.html` (accueil), `maquettes/ecrans.html` (autres écrans).

## Modules

| Module | Rôle | Fichiers RustDesk | Travail |
| --- | --- | --- | --- |
| Identité | nom, identifiants d'application, icônes | `libs/hbb_common` (`APP_NAME`, `ORG`), `res/`, projets `flutter/{macos,windows,linux,android,ios}` | modifier |
| Réglages imposés | aucun serveur, accès par IP, découverte locale, français | `src/common.rs`, `src/rendezvous_mediator.rs` | modifier |
| Interface | thème Socle, écrans des maquettes | `flutter/lib/common.dart`, `flutter/lib/desktop/`, `flutter/lib/mobile/` | refaire l'habillage |
| Liste d'appareils | récents, favoris, réseau local, nom et deux adresses | `peer_tab_page.dart`, `peer_model.dart`, `src/lan.rs` | modifier |
| Voyant En ligne | test du port 21118 de chaque adresse | nouveau | ajouter |
| Capture, codecs, clavier, fichiers, terminal | le moteur | `libs/scrap`, `libs/enigo`, `src/server/` | inchangé |
| Barre de menus | icône et menu | `src/tray.rs` | modifier |

`custom.txt`, la personnalisation prévue par RustDesk, doit être signé par leur clé. mREMOTE écrit donc ses réglages dans le code.

## Données

Tout reste sur la machine, dans les fichiers de configuration de RustDesk, rangés sous le nom mREMOTE.

| Donnée | Contenu |
| --- | --- |
| Configuration | mot de passe, droits, port, réseaux autorisés |
| Appareils | un fichier par appareil : nom, adresse, système, mot de passe mémorisé (chiffré) |
| Ajout | seconde adresse (VPN) par appareil |

## Flux

1. Trouver : découverte sur le réseau local, ou adresse saisie.
2. Choisir l'adresse : réseau de la maison d'abord, puis VPN.
3. Se connecter : TCP direct vers le port 21118, puis mot de passe.
4. Contrôler : image et son vers le contrôleur, clavier, souris et fichiers dans les deux sens.

## Chiffrement

RustDesk ne chiffre pas la connexion directe par IP : la clé de la machine contrôlée lui vient normalement du serveur (`src/client.rs`). Le VPN protège le trajet hors de la maison ; le réseau local reste en clair.

Retenu : à la première connexion, les deux machines échangent leurs clés, l'utilisateur compare un code de 6 chiffres, puis tout est chiffré. Conséquence : un client RustDesk officiel ne pourrait plus se connecter à mREMOTE.

## Fabrication

| Cible | Où | Outils (ceux de la version 1.5.5) |
| --- | --- | --- |
| macOS | ce Mac | Rust 1.81, Flutter 3.44.9, vcpkg (commit `9e593bb1`) |
| Android | ce Mac | Flutter 3.24.5, NDK |
| iOS | ce Mac, compte développeur Apple | Xcode |
| Windows, Linux | GitHub Actions | workflow `flutter-build.yml` adapté |

Les compilations passent par `calcul-lourd`.

## Étapes

1. Cloner RustDesk 1.5.5 à la racine et compiler sans rien changer (Mac).
2. Identité et réglages imposés ; essai entre deux machines.
3. Interface Socle, voyant En ligne, barre de menus.
4. Chiffrement.
5. Android, iOS, puis Windows et Linux.

Une étape n'est finie que si l'essai correspondant réussit sur une vraie connexion.
