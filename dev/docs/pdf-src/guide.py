"""mREMOTE, document « Guide d'utilisation » (FR | EN)."""
from socle_pdf import *

d = Doc("guide", ("Guide d'utilisation", "User Guide"), "cover-guide.jpg")
d.cover(("Installer mREMOTE, ajouter un appareil, jumeler deux Mac et régler ce qu'un visiteur a le droit de faire.",
         "Install mREMOTE, add a device, pair two Macs and set what a visitor is allowed to do."))
d.toc()

# 1
d.opener("1", ("Installer et autoriser", "Install and allow"),
         ("À faire une fois sur chaque Mac. Il faut une puce Apple ; le paquet a été essayé avec macOS 15.6.",
          "Once on each Mac. It needs an Apple chip; the package was tried on macOS 15.6."),
         "ch-adresse.jpg", ("Installation", "Setup"))

d.add(title(("Installation", "Setup"), ("Sur le Mac à contrôler", "On the Mac to be controlled")) +
      steps([("Copiez <b>mREMOTE.zip</b> sur ce Mac (par AirDrop, par exemple), décompressez-le et glissez mREMOTE dans Applications.",
              "Copy <b>mREMOTE.zip</b> to that Mac (over AirDrop, for instance), unzip it and drag mREMOTE into Applications."),
             ("Ouvrez mREMOTE. macOS signale une application téléchargée : cliquez « Ouvrir ».",
              "Open mREMOTE. macOS warns that the app was downloaded: click “Open”."),
             ("Cliquez « Configurer » sur la carte des autorisations, puis activez mREMOTE dans « Enregistrement de l'écran et de l'audio système » et dans « Accessibilité ». Quittez et rouvrez quand macOS le demande.",
              "Click “Configure” on the permissions card, then turn mREMOTE on under “Screen & System Audio Recording” and “Accessibility”. Quit and reopen when macOS asks."),
             ("Si macOS parle du « sélecteur de fenêtre privée », cliquez « Autoriser ». La question revient de temps en temps.",
              "If macOS mentions the “private window picker”, click “Allow”. The question comes back now and then."),
             ("Laissez mREMOTE ouvert. Sans lui, ce Mac n'est pas joignable.",
              "Leave mREMOTE open. Without it, this Mac cannot be reached.")]) +
      note(("Pour dépanner un Mac en l'absence de son propriétaire, définissez-y un mot de passe permanent dans Réglages, Sécurité.",
            "To help on a Mac while its owner is away, set a permanent password there under Settings, Security.")),
      ("Installation", "Setup"))

# 2
d.opener("2", ("La fenêtre et les appareils", "The window and your devices"),
         ("À gauche, ce Mac. À droite, les appareils que vous voulez joindre.",
          "This Mac on the left. The devices you want to reach on the right."),
         "cover-presentation.jpg", ("Appareils", "Devices"), right=True)

d.add(title(("Fenêtre", "Window"), ("Ce que montre l'écran", "What the screen shows")) +
      table((["Zone", "Contenu"], ["Area", "Contents"]),
            [(["Cet appareil", "Les adresses de ce Mac : réseau local et, s'il y en a un, VPN"], ["This device", "This Mac's addresses: local network and, if there is one, VPN"]),
             (["Mot de passe à usage unique", "À donner à la personne qui se connecte ; la flèche en crée un autre"], ["One-time password", "Give it to the person connecting; the arrow makes a new one"]),
             (["Quand on me contrôle", "Quatre interrupteurs : autoriser le contrôle, presse-papiers, fichiers, son"], ["When someone controls me", "Four switches: allow control, clipboard, files, sound"]),
             (["Barre de connexion", "Une adresse IP, puis Fichiers, Terminal ou Se connecter"], ["Connection bar", "An IP address, then Files, Terminal or Connect"]),
             (["Onglets", "Récents, Favoris, Réseau local"], ["Tabs", "Recent, Favorites, Local network"]),
             (["Voyant", "En ligne ou Éteint, revérifié toutes les 15 secondes"], ["Status", "Online or Off, checked again every 15 seconds"])]),
      ("Fenêtre", "Window"))

d.add(title(("Appareils", "Devices"), ("Ajouter un appareil", "Add a device")) +
      steps([("Cliquez <b>Ajouter</b>.", "Click <b>Add</b>."),
             ("Donnez un nom et l'adresse affichée sur l'autre Mac, sous « Cet appareil ».", "Enter a name and the address shown on the other Mac, under “This device”."),
             ("Pour le joindre hors de la maison, ajoutez son adresse VPN.", "To reach it away from home, add its VPN address."),
             ("Laissez « Ajouter aux favoris » activé pour le retrouver dans l'onglet Favoris.", "Keep “Add to favorites” on to find it in the Favorites tab."),
             ("Double-cliquez sur l'appareil pour vous connecter.", "Double-click the device to connect.")]) +
      note(("mREMOTE essaie d'abord l'adresse de la maison, puis l'adresse VPN. Ajouter de nouveau la même adresse avec un champ vide conserve le nom et l'adresse VPN déjà saisis.",
            "mREMOTE tries the home address first, then the VPN address. Adding the same address again with an empty field keeps the name and VPN address you had entered.")) +
      text("L'onglet <b>Réseau local</b> liste les machines mREMOTE trouvées autour de vous, désignées par leur adresse.",
           "The <b>Local network</b> tab lists the mREMOTE machines found around you, identified by their address."),
      ("Appareils", "Devices"))

# 3
d.opener("3", ("Première connexion", "First connection"),
         ("Les deux machines échangent leurs clés et affichent un code à comparer.",
          "The two machines exchange keys and show a code to compare."),
         "ch-code.jpg", ("Jumelage", "Pairing"))

d.add(title(("Jumelage", "Pairing"), ("Le code à six chiffres", "The six-digit code")) +
      steps([("Lancez la connexion depuis votre Mac. Un code s'affiche chez vous et, sur l'autre Mac, dans la colonne de gauche.", "Start the connection from your Mac. A code appears on your side and in the left column of the other Mac."),
             ("Comparez. S'il est identique, cliquez <b>Codes identiques</b>. Sinon, fermez.", "Compare. If it matches, click <b>Codes match</b>. If not, close."),
             ("Saisissez le mot de passe affiché sur l'autre Mac, ou demandez à la personne de cliquer « Accepter ».", "Type the password shown on the other Mac, or ask the person there to click “Accept”.")]) +
      note(("Si une adresse connue répond avec une autre clé, mREMOTE vous prévient. Ne continuez que si mREMOTE a été réinstallé sur cette machine et si le code est identique.",
            "If a known address answers with a different key, mREMOTE warns you. Continue only if mREMOTE was reinstalled on that machine and the code matches.")) +
      text("Un tunnel réseau ne jumelle pas : faites d'abord une connexion ordinaire à la machine.",
           "A network tunnel does not pair: connect to the machine normally first."),
      ("Jumelage", "Pairing"))

# 4
d.opener("4", ("Réglages et dépannage", "Settings and troubleshooting"),
         ("La langue, le mot de passe permanent et les pannes les plus simples.",
          "Language, permanent password and the simplest faults."),
         "ch-controle.jpg", ("Réglages", "Settings"), right=True)

d.add(title(("Réglages", "Settings"), ("Et quand ça ne marche pas", "And when it does not work")) +
      text("Le bouton <b>Réglages</b> ouvre les pages de RustDesk : langue et apparence dans Général, mot de passe permanent dans Sécurité. mREMOTE démarre en français. Cliquez « Terminé » pour revenir aux appareils.",
           "The <b>Settings</b> button opens the RustDesk pages: language and theme under General, permanent password under Security. mREMOTE starts in French. Click “Done” to go back to your devices.") +
      table((["Symptôme", "À vérifier"], ["Symptom", "Check"]),
            [(["Appareil « Éteint »", "mREMOTE est ouvert sur l'autre Mac, l'adresse est la bonne, le VPN est actif hors de la maison"], ["Device shows “Off”", "mREMOTE is open on the other Mac, the address is right, the VPN is on when you are away"]),
             (["Écran noir ou clavier sans effet", "Les deux autorisations macOS sur le Mac contrôlé, puis relancer mREMOTE"], ["Black screen or dead keyboard", "Both macOS permissions on the controlled Mac, then relaunch mREMOTE"]),
             (["« L'échange sécurisé a échoué »", "Les deux machines doivent utiliser mREMOTE ; un client RustDesk officiel est refusé"], ["“The secure exchange failed”", "Both machines need mREMOTE; an official RustDesk client is refused"]),
             (["Réseau local vide", "Les deux Mac sont sur le même réseau ; sinon, saisissez l'adresse avec « Ajouter »"], ["Empty Local network tab", "Both Macs are on the same network; otherwise enter the address with “Add”"])]) +
      identity("mREMOTE est une version modifiée de RustDesk 1.5.5, sous licence AGPL-3.0.", "mREMOTE is a modified version of RustDesk 1.5.5, under the AGPL-3.0 license."),
      ("Réglages", "Settings"))
