"""mREMOTE, document « Présentation » (FR | EN)."""
from socle_pdf import *

d = Doc("presentation", ("Présentation", "Overview"), "cover-presentation.jpg")
d.cover(("Contrôler les Mac de la maison, et par VPN depuis l'extérieur, sans passer par le serveur de quelqu'un d'autre.",
         "Control the Macs at home, and over VPN from outside, without going through someone else's server."))
d.toc(art="cover-guide.jpg")

d.opener("1", ("Pourquoi mREMOTE", "Why mREMOTE"),
         ("RustDesk sait déjà montrer et piloter un écran à distance. mREMOTE en garde le moteur et retire le serveur : on se joint par adresse IP.",
          "RustDesk already shows and drives a remote screen. mREMOTE keeps its engine and drops the server: you reach a machine by its IP address."),
         "ch-controle.jpg", ("Présentation", "Overview"))

d.add(title(("Présentation", "Overview"), ("Ce que fait mREMOTE", "What mREMOTE does")) +
      cards([("Sans serveur", "Aucun compte, aucune inscription, aucun identifiant à retenir. La connexion va d'un Mac à l'autre, sur le réseau local ou par le VPN.",
              "No server", "No account, no sign-up, no ID to remember. The connection goes from one Mac to the other, on the local network or over the VPN."),
             ("Chiffré", "RustDesk laisse en clair les connexions directes par IP. mREMOTE les chiffre, après comparaison d'un code à six chiffres à la première connexion.",
              "Encrypted", "RustDesk leaves direct IP connections unencrypted. mREMOTE encrypts them, after you compare a six-digit code on first connection."),
             ("Deux adresses", "Chaque appareil peut avoir une adresse à la maison et une adresse VPN. mREMOTE essaie la première, puis la seconde.",
              "Two addresses", "Each device can have a home address and a VPN address. mREMOTE tries the first, then the second."),
             ("Ce qu'on autorise", "Contrôle, presse-papiers, fichiers et son se coupent chacun d'un interrupteur sur la machine visitée.",
              "What you allow", "Control, clipboard, files and sound each have their own switch on the visited machine.")]),
      ("Présentation", "Overview"))

d.opener("2", ("Comment ça marche", "How it works"),
         ("Trouver la machine, comparer le code, donner le mot de passe.",
          "Find the machine, compare the code, give the password."),
         "ch-code.jpg", ("Fonctionnement", "How it works"), right=True)

d.add(title(("Fonctionnement", "How it works"), ("En quatre étapes", "In four steps")) +
      steps([("<b>Trouver.</b> La machine apparaît dans l'onglet Réseau local, ou vous saisissez son adresse.", "<b>Find.</b> The machine shows up in the Local network tab, or you type its address."),
             ("<b>Vérifier.</b> La première fois, le même code doit s'afficher des deux côtés.", "<b>Check.</b> The first time, the same code must appear on both sides."),
             ("<b>Autoriser.</b> Mot de passe à usage unique, mot de passe permanent ou bouton « Accepter ».", "<b>Authorize.</b> One-time password, permanent password or the “Accept” button."),
             ("<b>Agir.</b> Voir et piloter l'écran, transférer des fichiers ou ouvrir un terminal.", "<b>Act.</b> See and drive the screen, transfer files or open a terminal.")]),
      ("Fonctionnement", "How it works"))

d.opener("3", ("En bref", "At a glance"),
         ("La fiche technique et l'état actuel du projet.", "Technical facts and where the project stands."),
         "ch-adresse.jpg", ("En bref", "At a glance"))

d.add(title(("En bref", "At a glance"), ("Fiche et limites", "Facts and limits")) +
      table((["Sujet", "Détail"], ["Topic", "Detail"]),
            [(["Base", "RustDesk 1.5.5, licence AGPL-3.0"], ["Based on", "RustDesk 1.5.5, AGPL-3.0 license"]),
             (["Système", "Mac à puce Apple, essayé avec macOS 15.6"], ["System", "Mac with Apple chip, tried on macOS 15.6"]),
             (["Réseau", "TCP, port 21118"], ["Network", "TCP, port 21118"]),
             (["Langues", "Français par défaut ; textes propres à mREMOTE aussi en anglais, espagnol et italien"], ["Languages", "French by default; mREMOTE's own texts also in English, Spanish and Italian"])]) +
      h3(("Ce qui n'est pas là", "What is not there")) +
      bullets([("Pas de version Windows, Linux, Android ou iOS compilée à ce jour.", "No Windows, Linux, Android or iOS build yet."),
               ("Un client RustDesk officiel ne peut pas se connecter à mREMOTE.", "An official RustDesk client cannot connect to mREMOTE."),
               ("Le contrôle de l'écran n'a pas encore été essayé d'un Mac à l'autre ; le chiffrement et le jumelage l'ont été.", "Screen control has not yet been tried from one Mac to another; encryption and pairing have."),
               ("Hors de la maison, il faut un VPN : mREMOTE n'ouvre pas de chemin à travers la box.", "Away from home you need a VPN: mREMOTE does not open a way through your router.")]) +
      identity("mREMOTE fait partie du DESKTOP MAC TOOLKIT.", "mREMOTE is part of the DESKTOP MAC TOOLKIT."),
      ("En bref", "At a glance"))
