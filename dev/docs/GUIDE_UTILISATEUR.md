# mREMOTE : guide d'utilisation

mREMOTE montre et pilote un Mac à distance, sur le réseau de la maison ou par VPN, sans serveur extérieur. C'est une version modifiée de RustDesk 1.5.5 (licence AGPL-3.0).

## Installer

Il faut un Mac à puce Apple. Le paquet a été essayé avec macOS 15.6.

1. Copiez `mREMOTE.zip` sur le Mac à contrôler (par AirDrop, par exemple), décompressez-le et glissez mREMOTE dans Applications.
2. Ouvrez mREMOTE. macOS signale une application téléchargée : cliquez « Ouvrir ».
3. Cliquez « Configurer » sur la carte des autorisations, puis activez mREMOTE dans « Enregistrement de l'écran et de l'audio système » et dans « Accessibilité ». Quittez et rouvrez quand macOS le demande.
4. Si macOS parle du « sélecteur de fenêtre privée », cliquez « Autoriser ». La question revient de temps en temps.
5. Laissez mREMOTE ouvert. Sans lui, ce Mac n'est pas joignable.

## La fenêtre

- **Cet appareil** : les adresses de ce Mac (réseau local et VPN).
- **Mot de passe à usage unique** : à donner à la personne qui se connecte. La flèche en crée un autre.
- **Quand on me contrôle** : autoriser le contrôle, presse-papiers, fichiers, son.
- **Barre de connexion** : saisissez une adresse IP, puis « Fichiers », « Terminal » ou « Se connecter ».
- **Onglets** : Récents, Favoris, Réseau local. Le voyant « En ligne » ou « Éteint » est revérifié toutes les 15 secondes.

## Ajouter un appareil

1. Cliquez « Ajouter ».
2. Donnez un nom et l'adresse affichée sur l'autre Mac. Hors de la maison, ajoutez son adresse VPN.
3. Double-cliquez sur l'appareil.

mREMOTE essaie d'abord l'adresse de la maison, puis l'adresse VPN. Ajouter de nouveau la même adresse avec un champ vide conserve le nom et l'adresse VPN déjà saisis.

L'onglet « Réseau local » liste les machines mREMOTE trouvées autour de vous, désignées par leur adresse.

## Première connexion

1. Un code à 6 chiffres s'affiche chez vous et, sur l'autre Mac, dans la colonne de gauche.
2. S'il est identique, cliquez « Codes identiques ». Sinon, fermez.
3. Saisissez le mot de passe affiché sur l'autre Mac, ou demandez à la personne de cliquer « Accepter ».

Si une adresse connue répond avec une autre clé, mREMOTE vous prévient. Ne continuez que si mREMOTE a été réinstallé sur cette machine et si le code est identique. Un tunnel réseau ne jumelle pas : faites d'abord une connexion ordinaire.

## Réglages

Le bouton « Réglages » ouvre les pages de RustDesk : langue et apparence dans Général, mot de passe permanent dans Sécurité (utile pour dépanner un Mac en l'absence de son propriétaire). mREMOTE démarre en français. « Terminé » ramène aux appareils.

## Quand ça ne marche pas

| Symptôme | À vérifier |
| --- | --- |
| Appareil « Éteint » | mREMOTE est ouvert sur l'autre Mac, l'adresse est la bonne, le VPN est actif hors de la maison |
| Écran noir ou clavier sans effet | Les deux autorisations macOS sur le Mac contrôlé, puis relancer mREMOTE |
| « L'échange sécurisé a échoué » | Les deux machines doivent utiliser mREMOTE ; un client RustDesk officiel est refusé |
| Réseau local vide | Les deux Mac sont sur le même réseau ; sinon, saisissez l'adresse avec « Ajouter » |

## Limites actuelles

- Pas de version Windows, Linux, Android ou iOS compilée à ce jour.
- Le contrôle de l'écran n'a pas encore été essayé d'un Mac à l'autre ; le chiffrement et le jumelage l'ont été.
- Hors de la maison, il faut un VPN.
