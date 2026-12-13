---
title: Pagination
tags:
  - pagination
  - offset
  - keyset
date: 2026-09-21
publish: false
---
# Pagination d'une API

## Vue d'ensemble

| |Offset / limit|Keyset (curseur)|Since (par temps / ID)|
|---|---|---|---|
|Saut à la page N|oui|non|non|
|Perf sur grosse table|mauvaise en profondeur|constante (avec index)|constante (avec index)|
|Stable si les données bougent|non|oui|oui|
|Complexité|faible|moyenne|faible|
|Total d'éléments facile|non (coûteux)|non|non|
|Cas typique|back-office, petites tables|listes longues, explorateur de fichiers|synchronisation, journaux|

---

## 1. Offset / limit

```
GET /nodes?limit=50&offset=100
GET /nodes?page=3&per_page=50
```

```sql
SELECT ... ORDER BY name LIMIT 50 OFFSET 100;
```

**Avantages**

- Très simple à implémenter.
- Permet de sauter à la page N et d'afficher « page 3 sur 12 ».

**Inconvénients**

- **Lent sur les grands décalages** : la base lit puis jette les N premières lignes.
- **Incohérent si les données changent** : une insertion ou suppression pendant la navigation provoque des doublons ou des éléments manqués.
- Le `COUNT(*)` total est coûteux sur de grosses tables.

**Quand l'utiliser** : petites tables, interfaces d'administration, besoin de « aller à la page N ».

---

## 2. Keyset / seek (pagination par clé de tri)

```
GET /nodes?limit=50&after=<dernier_élément_vu>
```

```sql
SELECT ... FROM nodes
WHERE parent_id = $1
  AND (kind, lower(name), id) > ($2, $3, $4)
ORDER BY kind ASC, lower(name) ASC, id ASC
LIMIT $5;
```

**Avantages**

- Performance **constante** quelle que soit la profondeur (avec le bon index).
- Résultats **stables** même si les données changent.

**Inconvénients**

- Pas de saut direct à la page N.
- Exige un **tri total et déterministe** : le dernier critère doit être unique (l'`id`) pour départager les égalités.
- Requêtes plus délicates (comparaison de tuples), la page précédente demande une requête dédiée (tri inversé).

**Index nécessaire** : il doit correspondre exactement à l'expression de tri.

```sql
CREATE INDEX idx_nodes_children_keyset
ON nodes (parent_id, kind, lower(name), id)
WHERE trashed_at IS NULL;
```

**Quand l'utiliser** : listes longues ou infinies, explorateur de fichiers, flux.

---

## 3. Curseur opaque

Ce n'est pas une méthode de requête distincte : c'est la **présentation** du keyset. L'API renvoie un jeton encodé au lieu d'exposer les valeurs de tri.

```json
{
  "items": [],
  "next_cursor": "eyJ2IjoxLCJraW5kIjoiZm9sZGVyIiwibmFtZSI6ImRvY3MiLCJpZCI6Ii4uLiJ9",
  "has_more": true
}
```

```
GET /nodes?limit=50&cursor=eyJ2IjoxLC...
```

**Avantages**

- Le client ne dépend pas de la structure interne : le tri ou l'implémentation peut changer sans casser l'API.
- Évite que le client fabrique des valeurs arbitraires.

**Bonnes pratiques**

- Encoder en base64url un JSON contenant les valeurs de tri et un **numéro de version** (`"v": 1`).
- Signer (HMAC) ou chiffrer le curseur si on veut empêcher toute falsification.
- Renvoyer une erreur claire (`400 Bad Request`) si le curseur est invalide, périmé ou d'une version inconnue.
- Lier le curseur au contexte de la requête (ex. `parent_id`) pour qu'il ne soit pas réutilisable ailleurs.

**Quand l'utiliser** : presque toujours, dès qu'on fait du keyset.

---

## 4. Pagination « since » (par temps ou ID croissant)

```
GET /events?since_id=12345&limit=100
GET /events?created_after=2026-12-13T10:00:00Z
```

C'est un keyset simplifié sur **une seule colonne croissante** (UUID v7, timestamp, numéro de séquence).

**Avantages**

- Idéal pour la **synchronisation incrémentale** : « donne-moi ce qui a changé depuis ma dernière visite ».

**Inconvénients / pièges**

- Ne convient que si le tri naturel est cette colonne unique et croissante.
- **Timestamps identiques** : ajouter l'id comme critère de départage.
- **Transactions validées dans le désordre** : une ligne avec un id plus ancien peut apparaître après coup, et être ratée. Utiliser un journal de changements (`change_log` avec séquence) plutôt que `created_at`.
- Ne détecte pas les suppressions sauf si on garde des « tombstones » (marqueurs de suppression).

**Quand l'utiliser** : journaux, événements, synchronisation des clients d'un drive.

---

## Format de réponse recommandé

```json
{
  "items": [],
  "next_cursor": "abc123",
  "has_more": true
}
```

- Renvoyer `next_cursor` à `null` (ou l'omettre) quand il n'y a plus de page.
- Ne pas faire deviner au client s'il reste des données : fournir `has_more`.

## Astuces pratiques

- **Demander `limit + 1` lignes** en base : si on en reçoit `limit + 1`, il reste une page suivante. On retourne `limit` éléments et on fabrique le curseur à partir du dernier retourné. Pas besoin de `COUNT`.
- **Plafonner `limit`** côté serveur (par exemple 200 maximum) et définir une valeur par défaut raisonnable.
- **Tri déterministe obligatoire** : toujours terminer le `ORDER BY` par une colonne unique.
- **Nombre total** : si nécessaire, l'exposer à part (endpoint dédié ou valeur approximative), pas dans chaque page.
- **Cohérence des filtres** : si le client change un filtre ou un tri, il doit repartir sans curseur.
- **Tester** avec des données ayant des valeurs de tri identiques (mêmes noms, majuscules/minuscules différentes) pour vérifier qu'aucun élément n'est perdu ni dupliqué entre deux pages.
