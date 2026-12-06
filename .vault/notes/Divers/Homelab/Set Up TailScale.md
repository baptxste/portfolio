---
title: Set Up TailScale
tags:
  - homelab
  - network
  - vpn
date: 2026-09-21
publish: false
---
# Mise en place de Tailscale (minimum) pour accéder à mon serveur

Objectif : dès que le serveur maison est connecté à Internet, il est joignable depuis mon téléphone et mes appareils, sans DDNS, sans redirection de port, même derrière un CGNAT.

Hypothèse : serveur sous Linux (Debian/Ubuntu).

> Note : les clients Tailscale sont libres, mais le serveur de coordination ne l'est pas. Si la contrainte « 100 % open source » devient prioritaire, migrer vers Headscale (voir la dernière section).

---

## 1. Créer le compte

1. Aller sur https://tailscale.com et se connecter avec un compte existant (Google, GitHub, Microsoft, Apple).
2. Activer la double authentification (MFA ou passkey) sur ce compte, car il n'y a pas de mot de passe Tailscale : l'identité vient de ce fournisseur.
3. Idéalement, utiliser un compte dédié plutôt que son compte principal.

Cela crée le « tailnet », le réseau privé.

## 2. Installer sur le serveur

```bash
curl -fsSL https://tailscale.com/install.sh | sh
sudo tailscale up
```

- `tailscale up` affiche une URL : l'ouvrir sur n'importe quel appareil et valider la connexion.
- Le service démarre ensuite automatiquement à chaque boot et se reconnecte tout seul dès que le serveur a Internet.

## 3. Installer sur le téléphone

1. Installer l'application Tailscale (App Store ou Play Store).
2. Se connecter avec le même compte.
3. Activer la connexion.

## 4. Tester

Sur le serveur :

```bash
tailscale ip -4        # affiche l'IP du type 100.x.y.z
```

Depuis le téléphone, en 4G pour faire un vrai test, ouvrir cette adresse (ou le nom de la machine grâce à MagicDNS) dans un navigateur ou une application SSH.

---

## 5. Réglages de sécurité à faire tout de suite

### Console d'administration (https://login.tailscale.com)

- Activer **Device approval** : tout nouvel appareil doit être validé manuellement.
- Ne pas désactiver à la main l'expiration de clé du serveur. Le taguer à la place (voir ACL ci-dessous) : une machine taguée n'expire pas et ses droits dépendent des ACL.
- Ne pas activer **Funnel** (exposition publique) ni **exit node** tant que ce n'est pas nécessaire.
- Optionnel : activer **Tailnet Lock** (`tailscale lock init`) pour que tout nouvel appareil doive être signé par un appareil de confiance.

### ACL minimale (menu _Access controls_)

Remplacer l'adresse par la sienne :

```json
{
  "tagOwners": {
    "tag:server": ["ton@email.com"]
  },
  "acls": [
    {
      "action": "accept",
      "src": ["ton@email.com"],
      "dst": ["tag:server:22,443"]
    }
  ]
}
```

Seul mon compte peut joindre le serveur, sur SSH et HTTPS uniquement. Le serveur n'a aucune règle sortante : il ne peut joindre personne.

Puis taguer le serveur :

```bash
sudo tailscale up --advertise-tags=tag:server
```

### Durcissement du serveur

- Firewall local : n'autoriser que l'interface `tailscale0` et les ports voulus (exemple avec `ufw` ci-dessous).
- SSH par clés uniquement, mots de passe désactivés.
- Mises à jour automatiques activées (`unattended-upgrades` sur Debian/Ubuntu).
- Garder un accès console physique au serveur (écran/clavier) au cas où le VPN ne fonctionne plus.

```bash
sudo ufw default deny incoming
sudo ufw allow in on tailscale0 to any port 22 proto tcp
sudo ufw allow in on tailscale0 to any port 443 proto tcp
sudo ufw enable
```

> Attention : avant d'activer `ufw`, vérifier qu'on garde un accès (console physique ou SSH via Tailscale) pour ne pas se verrouiller dehors.

---

## 6. Option : accéder à tout le réseau maison (subnet router)

Par défaut, seuls les appareils où Tailscale est installé sont joignables. Pour atteindre aussi le reste du LAN (ou plus tard le réseau du cluster) :

```bash
echo 'net.ipv4.ip_forward = 1' | sudo tee /etc/sysctl.d/99-tailscale.conf
sudo sysctl -p /etc/sysctl.d/99-tailscale.conf
sudo tailscale up --advertise-routes=192.168.1.0/24 --advertise-tags=tag:server
```

Remplacer le réseau par le sien, puis approuver la route dans la console (_Machines_, menu de la machine, _Edit route settings_). Ajouter ensuite une règle d'ACL pour limiter qui peut utiliser cette route. À ne faire que si c'est nécessaire : un subnet router compromis donne accès à tout le réseau annoncé.

---

## 7. Se déconnecter

|Besoin|Commande ou action|
|---|---|
|Couper temporairement (reste enregistré)|`sudo tailscale down` (reconnecter avec `sudo tailscale up`)|
|Arrêter le service et l'empêcher de démarrer|`sudo systemctl stop tailscaled && sudo systemctl disable tailscaled`|
|Se désenregistrer du compte|`sudo tailscale logout`|
|Retirer la machine à distance (perdue, volée, inaccessible)|Console, onglet _Machines_, menu, _Delete_|
|Désinstaller|`sudo apt remove --purge tailscale`|

Attention : si on se connecte au serveur uniquement via Tailscale, couper Tailscale coupe aussi la session. Garder un second accès avant de le faire.

---

## 8. Plus tard : migrer vers Headscale (si besoin du 100 % open source)

- Les clients restent les mêmes ; seule l'URL du serveur de connexion change (`tailscale up --login-server https://headscale.exemple.tld`).
- Headscale doit tourner sur une machine à adresse fixe et joignable (typiquement le VPS relais prévu pour l'exposition publique), hors du cluster.
- Garder les ACL dans un fichier versionné dans Git pour faciliter la migration.
- Prévoir un plan B (WireGuard pur prêt à activer) si le service de coordination est indisponible.

## Checklist rapide

- [ ] Compte dédié avec MFA
- [ ] Tailscale installé et connecté sur le serveur
- [ ] Tailscale installé et connecté sur le téléphone
- [ ] Test depuis la 4G réussi
- [ ] Device approval activé
- [ ] ACL restrictives en place, serveur tagué
- [ ] Firewall local et SSH par clés
- [ ] Mises à jour automatiques activées
- [ ] Accès console physique conservé