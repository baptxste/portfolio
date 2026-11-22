---
title: Archicture Réseau
tags:
  - homelab
  - architecture
  - network
date: 2026-11-22
publish: true
---
# Architecture réseau du homelab

Document de conception : réseau, exposition des services et plateforme Kubernetes. Objectifs : héberger de nombreux services sur Kubernetes (Traefik), en exposer certains depuis l'extérieur (pas tous), avec un niveau de sécurité maximal et le plus de briques open source et auto-hébergeables possible.

## Sommaire

1. [Principes directeurs](#1-principes-directeurs)
2. [Vue d'ensemble du périmètre](#2-vue-densemble-du-p%C3%A9rim%C3%A8tre)
3. [Chemins d'accès : public et privé](#3-chemins-dacc%C3%A8s--public-et-priv%C3%A9)
4. [Plateforme Kubernetes (VLAN 30)](#4-plateforme-kubernetes-vlan-30)
5. [Choix technologiques](#5-choix-technologiques)
6. [Automatisation et infrastructure as code](#6-automatisation-et-infrastructure-as-code)
7. [Limites de l'auto-hébergement](#7-limites-de-lauto-h%C3%A9bergement)
8. [Points de vigilance](#8-points-de-vigilance)
9. [Ordre de mise en place conseillé](#9-ordre-de-mise-en-place-conseill%C3%A9)
10. [Questions ouvertes](#10-questions-ouvertes)

---

## 1. Principes directeurs

- **Privé par défaut.** Tout service est interne tant qu'il n'est pas explicitement rattaché à l'`IngressClass` public.
- **Deux chemins d'entrée distincts.** Un chemin public (minimal, durci) et un chemin privé (VPN).
- **Deny par défaut partout.** Entre VLANs (pare-feu) et entre namespaces (NetworkPolicies).
- **Aucun port ouvert chez soi** pour le chemin public : la connexion est initiée depuis le cluster vers un relais.
- **Administration isolée.** API Kubernetes, Proxmox, SSH et BMC ne sont joignables que depuis le VLAN d'administration ou le VPN.
- **Tout est dans Git.** Déploiement GitOps, secrets chiffrés, configuration reproductible.




## 2. Vue d'ensemble du périmètre

![[homelab_perimeter.png]]

|VLAN|Rôle|Contenu typique|
|---|---|---|
|10|Administration|Proxmox, BMC/IPMI, switch, accès admin|
|20|LAN de confiance|PC, téléphones|
|30|Kubernetes|Nœuds Talos, MetalLB, Traefik|
|40|IoT / invités|Appareils non fiables, Internet seul, aucun accès au LAN|

## 3. Chemins d'accès : public et privé
![[homelab_access.png]]
### Chemin public

- Un **VPS relais** héberge Pangolin (tunnel inversé basé sur WireGuard). L'agent **Newt**, dans le cluster, ouvre une connexion **sortante** vers le VPS : aucun port n'est ouvert sur la box.
- **CrowdSec** protège le VPS ; le **Traefik public** applique ensuite le bouncer CrowdSec, le SSO avec MFA (Authentik), le rate-limit et les headers de sécurité.
- Seuls les services explicitement choisis sont routés par ce Traefik.

### Chemin privé

- Un **VPN WireGuard** terminé sur OPNsense donne accès aux services internes. Alternatives : Headscale (serveur de contrôle Tailscale auto-hébergé) ou NetBird.
- Un **Traefik interne** reçoit une IP dédiée via **MetalLB** et n'est jamais routé vers Internet.
- **DNS split-horizon** : Unbound (ou AdGuard Home) fait pointer `*.home.tondomaine.fr` vers l'IP interne.
- **Certificats** : cert-manager avec Let's Encrypt en **DNS-01**, ce qui évite d'exposer quoi que ce soit pour obtenir un certificat. Une CA privée (step-ca) est possible pour les services purement internes.

## 4. Plateforme Kubernetes (VLAN 30)

![[homelab_k8s.png]]

### Mesures de sécurité dans le cluster

- **NetworkPolicies en deny par défaut** (Cilium), avec Hubble pour visualiser les flux.
- **Pod Security Standards** en mode `restricted`, appliqués et complétés par Kyverno.
- **Secrets** chiffrés : OpenBao avec External Secrets Operator dans le cluster, SOPS pour ceux versionnés dans Git.
- **Falco** pour la détection de comportements anormaux à l'exécution.
- **Filtrage de l'egress** des nœuds au niveau du pare-feu.
- **Talos Linux** : OS immuable, sans SSH, administré par API, ce qui réduit fortement la surface d'attaque.

## 5. Choix technologiques

|Rôle|Choix principal|Alternatives|Auto-hébergé|
|---|---|---|---|
|Pare-feu, routeur|OPNsense (Suricata, WireGuard, Unbound)|pfSense, VyOS|Oui|
|Tunnel public|Pangolin sur VPS (WireGuard, agent Newt)|frp, rathole, Cloudflare Tunnel|Logiciel libre, mais VPS loué|
|VPN privé|WireGuard natif sur OPNsense|Headscale, NetBird|Oui|
|OS des nœuds|Talos Linux (immuable, sans SSH)|k3s sur Debian, Flatcar|Oui|
|CNI et NetworkPolicies|Cilium (avec Hubble)|Calico|Oui|
|IP des services|MetalLB|Cilium L2 ou BGP, kube-vip|Oui|
|Ingress|Traefik, deux instances|Envoy Gateway|Oui|
|Certificats|cert-manager, Let's Encrypt en DNS-01|step-ca (CA privée)|Oui, sauf Let's Encrypt|
|DNS interne|Unbound ou AdGuard Home, plus external-dns|Technitium, CoreDNS|Oui|
|SSO|Authentik|Keycloak, Zitadel, Authelia|Oui|
|Anti-intrusion|CrowdSec et bouncer Traefik|fail2ban|Oui (console cloud optionnelle)|
|Secrets|OpenBao et External Secrets, SOPS pour Git|Vault, Infisical|Oui|
|Politiques, runtime|Kyverno, Falco|OPA Gatekeeper, Tetragon|Oui|
|GitOps|Argo CD et Forgejo|Flux, Gitea|Oui|
|Observabilité|Prometheus, Grafana, Loki, Alertmanager|VictoriaMetrics|Oui|
|Stockage|Longhorn|Rook-Ceph, OpenEBS|Oui|
|Sauvegardes|Velero et Kopia vers Garage ou MinIO|Restic, Borg|Oui, avec copie hors-site|
|Infrastructure as code|OpenTofu (fork libre de Terraform)|Terraform (licence BUSL, non open source)|Oui|
|Configuration des machines|Ansible|Salt, scripts shell versionnés|Oui|

## 6. Automatisation et infrastructure as code

Trois outils se partagent le travail, chacun sur sa couche. L'objectif est de pouvoir reconstruire le VPS, les VMs ou le cluster rapidement après un incident, et de documenter l'infrastructure par le code.

|Couche|Outil|Licence|Exemples dans ce homelab|
|---|---|---|---|
|Infrastructure déclarative|OpenTofu|MPL 2.0|VMs Proxmox, VPS relais, enregistrements DNS, bootstrap du cluster Talos (provider Talos), applications et groupes Authentik (provider dédié)|
|Configuration des machines|Ansible|GPLv3|Durcissement du VPS (SSH, pare-feu, mises à jour automatiques), installation de Pangolin et CrowdSec, configuration des hôtes Proxmox|
|Dans le cluster|Argo CD|Apache 2.0|Tout ce qui tourne sur Kubernetes (Traefik, cert-manager, Authentik, applications...)|

### OpenTofu plutôt que Terraform

Terraform est passé en 2023 sous licence BUSL (HashiCorp), qui est « source-available » mais pas open source. **OpenTofu**, fork de la Linux Foundation, reprend la même syntaxe et la plupart des providers : c'est lui qu'on retient pour rester dans le libre.

- L'état OpenTofu contient des secrets : le stocker sur un backend S3 auto-hébergé (Garage ou MinIO) avec le chiffrement natif de l'état activé.
- Les variables sensibles passent par SOPS (avec age) et non en clair dans Git.

### Limites à connaître

- **Talos n'a pas de SSH** : Ansible n'y sert à rien. Le cluster s'administre par API, avec OpenTofu (provider Talos) ou `talosctl`.
- **OPNsense** s'automatise moins bien : le provider OpenTofu et les collections Ansible communautaires couvrent surtout les règles, alias et VLANs, avec des trous. Parade classique : versionner le `config.xml` dans Git, chiffré avec SOPS puisqu'il contient des secrets.
- **Frontière avec Argo CD** : OpenTofu et Ansible préparent le terrain (machines, réseau, cluster nu), Argo CD prend le relais pour tout ce qui est déployé dans Kubernetes. Éviter de gérer les mêmes objets avec deux outils.

### Organisation du dépôt Git (proposition)

```text
homelab/
├── tofu/
│   ├── proxmox/          # VMs, réseau
│   ├── talos/            # bootstrap du cluster
│   ├── dns/              # enregistrements DNS
│   └── authentik/        # applications SSO, groupes
├── ansible/
│   ├── inventory/
│   ├── roles/
│   │   ├── hardening/    # SSH, pare-feu, mises à jour auto
│   │   ├── crowdsec/
│   │   └── pangolin/
│   └── playbooks/
├── gitops/               # lu par Argo CD
│   ├── infrastructure/   # MetalLB, cert-manager, Traefik...
│   └── apps/
└── opnsense/             # config.xml chiffré (SOPS)
```

## 7. Limites de l'auto-hébergement

Trois dépendances restent incontournables :

- Le **registrar** du nom de domaine.
- **Let's Encrypt** pour les certificats publiquement valides (la CA privée step-ca dispense de cette dépendance pour les services purement internes).
- Un **VPS ou une IP publique** quelque part pour le chemin public. Sans IP publique chez soi (CGNAT), c'est obligatoire ; c'est précisément ce que Pangolin permet de remplacer côté Cloudflare.

Alternative simple pour le chemin public : **Cloudflare Tunnel**. Il n'ouvre aucun port et ajoute un WAF, mais Cloudflare déchiffre le trafic et ses conditions d'utilisation limitent le streaming vidéo (Jellyfin par exemple).

## 8. Points de vigilance

- **TLS sur le VPS.** Si le VPS termine le TLS, il voit le trafic en clair. Pour limiter ce risque : passthrough TLS vers le Traefik public (à vérifier selon la version de Pangolin), ou durcissement poussé du VPS.
- **DNS-01.** Le fournisseur DNS du domaine doit disposer d'une API supportée par cert-manager. À vérifier avant d'acheter ou de transférer le domaine.
- **Exposition accidentelle.** Le Traefik interne ne doit jamais être joignable depuis le WAN ; à valider avec des tests depuis l'extérieur.
- **Sauvegardes.** Une copie hors-site (VPS ou stockage objet distant) est indispensable, en plus du stockage répliqué Longhorn.

## 9. Ordre de mise en place conseillé

1. OPNsense, VLANs et VPN WireGuard (avec sauvegarde du `config.xml` dans Git).
2. Dépôt Git (Forgejo), puis OpenTofu pour les VMs Proxmox et le bootstrap de Talos, avec Cilium et MetalLB. En parallèle, écrire et tester sur une VM le rôle Ansible de durcissement.
3. Traefik interne, cert-manager, DNS interne et Argo CD.
4. Couches sécurité et contrôle : Authentik, CrowdSec, Kyverno, OpenBao, Falco.
5. Observabilité et sauvegardes.
6. Chemin public en dernier : VPS (OpenTofu pour le créer, Ansible pour le durcir et installer Pangolin et CrowdSec), puis Newt et Traefik public, une fois que tout le privé tient.

## 10. Questions ouvertes

À préciser pour dimensionner le nombre de nœuds, le plan d'adressage des VLANs et les règles de pare-feu :

1. **Matériel** : nombre de machines, bare metal ou Proxmox, switch manageable (VLANs) ?
2. **FAI** : IP publique fixe, dynamique, ou CGNAT ?
3. **Services à exposer** : lesquels exactement (streaming, Nextcloud, blog...) ?
4. **Intermédiaire public** : Cloudflare acceptable, ou tout garder auto-hébergé (VPS relais) ?