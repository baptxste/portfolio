---
title: ID UUID ULID
tags:
  - code
  - id
  - uuid
date: 2026-12-13
publish: true
---
# Types d'identifiants 

## Vue d'ensemble

|Type|Taille|Triable par date|Révèle la date|Type natif Postgres|Usage typique|
|---|---|---|---|---|---|
|Auto-increment (`serial` / `bigint`)|32/64 bits|oui|indirectement (volume)|`integer` / `bigint`|tables internes simples|
|UUID v1|128 bits|non (mal ordonné)|oui (+ adresse MAC)|`uuid`|legacy, à éviter|
|UUID v4|128 bits (122 aléatoires)|non|non|`uuid`|id opaque, tokens|
|UUID v5|128 bits|non|non|`uuid`|id déterministe (hash)|
|UUID v7|128 bits|oui|oui (ms)|`uuid`|**clé primaire par défaut**|
|ULID|128 bits|oui|oui (ms)|non (`text` ou converti en `uuid`)|id court et lisible|
|Snowflake|64 bits|oui|oui|`bigint`|systèmes distribués à gros volume|
|NanoID / CUID2|variable|non|non|`text`|id court pour URLs|

---

## Détail par type

### Auto-increment (`serial`, `bigserial`, `identity`)

Entier incrémenté par la base.

- **+** Petit, rapide, très bon pour les index, lisible.
- **-** Prévisible (énumération : `/drive/1`, `/drive/2`...), révèle le volume de données, l'id n'est connu qu'après l'insertion, difficile à fusionner entre plusieurs bases ou à générer côté client.
- **Quand** : tables purement internes, jamais exposées.

### UUID v4 (aléatoire)

122 bits aléatoires, format `550e8400-e29b-41d4-a716-446655440000`.

- **+** Aucune information divulguée, impossible à deviner, standard partout.
- **-** Totalement aléatoire : insertions dispersées dans l'index B-tree, fragmentation, moins bonnes perfs en écriture sur grosses tables.
- **Quand** : identifiant public opaque, tokens, tables où la date de création doit rester secrète.

### UUID v5 (déterministe)

Hash (SHA-1) d'un namespace + un nom : même entrée, même UUID.

- **+** Reproductible, utile pour dédupliquer ou retrouver un id sans table de correspondance.
- **-** Devinable si l'entrée est connue.
- **Quand** : id dérivé d'une donnée stable (ex. un email, une URL).

### UUID v7 (RFC 9562)

48 bits de timestamp (ms) + bits aléatoires. Triable par date.

- **+** Bon pour les index (insertions « à la fin »), reste un vrai `uuid` (Diesel, SQLx, Postgres), générable côté application.
- **-** Révèle la date de création à la milliseconde.
- **Quand** : **choix par défaut pour une clé primaire** (drives, nodes, fichiers...).

```rust
// Cargo.toml : uuid = { version = "1", features = ["v7", "serde"] }
let id = Uuid::now_v7();
```

### ULID

48 bits de timestamp (ms) + 80 bits aléatoires, encodé en Base32 : `01ARZ3NDEKTSV4RRFFQ69G5FAV` (26 caractères).

- **+** Court, sans tirets, l'ordre alphabétique = ordre chronologique.
- **-** Pas de RFC, pas de type natif Postgres, crate dédié (`ulid`), mêmes fuites de date que v7.
- **Quand** : si tu veux un id lisible dans les URLs ou si ton écosystème l'utilise déjà. Sinon, UUID v7 est plus simple.

### Snowflake (Twitter, Discord)

64 bits : timestamp + id de machine + compteur.

- **+** Tient dans un `bigint`, triable, génération distribuée sans coordination.
- **-** Il faut gérer les ids de machines et l'horloge, la fuite de date est plus facile à exploiter.
- **Quand** : très gros volumes, architecture distribuée. Surdimensionné pour la plupart des projets.

### NanoID / CUID2

Chaînes aléatoires courtes (alphabet personnalisable).

- **+** Compactes, jolies dans les URLs.
- **-** Stockées en `text`, pas de standard.
- **Quand** : identifiants publics courts (liens de partage, slugs).

---

## Sensibilité : quand l'id fuit de l'information

Les ids avec timestamp (**UUID v7, ULID, Snowflake**) révèlent la date de création.

**Problèmes possibles**

- Date d'inscription ou de création visible publiquement.
- Estimation du rythme d'activité (nouveaux users/jour) par un tiers.
- Corrélation entre ressources créées au même moment.
- Information métier confidentielle (date d'une transaction, d'un signalement).

**Jamais** utiliser un ULID/UUID v7 comme secret (token, lien de partage, reset de mot de passe). Utiliser un token aléatoire cryptographique (128+ bits, UUID v4 au minimum).

**Pas gênant** quand l'id est interne, quand la date est déjà publique, ou quand des contrôles d'accès solides protègent la ressource.

---

## Bonne pratique : deux identifiants

Pour concilier performance et confidentialité :

|Colonne|Type|Rôle|
|---|---|---|
|`id`|UUID v7|clé primaire interne, clés étrangères|
|`public_id`|UUID v4 ou slug aléatoire|exposé dans les URLs et l'API|

---

## Recommandation (projet Rust + Diesel + Postgres)

- **Clés primaires** (drives, nodes, memberships) : **UUID v7**, généré dans le domaine ou la couche application (`Uuid::now_v7()`), pas par un `DEFAULT` en base. L'id est ainsi connu avant l'insertion (utile pour un Unit of Work) et les tests sont plus simples.
- **Users exposés publiquement** : réfléchir à un `public_id` en v4 si la date d'inscription est sensible.
- **Tokens et liens de partage** : aléatoire cryptographique, jamais v7 ni ULID.