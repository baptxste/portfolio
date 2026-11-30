---
title: Apprentissage par Renforcement
tags:
  - RL
date: 2026-11-29
publish: true
---
# Apprentissage par Renforcement

Un **agent** apprend à choisir des actions en interagissant avec un **environnement**, dans le but de maximiser une récompense cumulée.

## La boucle agent / environnement

À chaque pas de temps $t$ :

1. L'agent observe l'état $s_t$
2. Il choisit une action $a_t$
3. L'environnement renvoie une récompense $r_t$ et un nouvel état $s_{t+1}$

L'agent n'a pas de « bonnes réponses » à imiter : il apprend par essais et erreurs, à partir du signal de récompense.

## Vocabulaire minimal

|Terme|Symbole|Signification|
|---|---|---|
|État|$s$|Situation de l'agent dans l'environnement|
|Action|$a$|Décision de l'agent|
|Récompense|$r$|Signal immédiat renvoyé par l'environnement|
|Politique|$\pi(a \mid s)$|Façon dont l'agent choisit ses actions|
|Retour|$G_t$|Somme des récompenses futures actualisées|
|Facteur d'actualisation|$\gamma$|Poids donné au futur par rapport au présent|
|Fonction de valeur d'état|$V^\pi(s)$|Retour espéré à partir de $s$ en suivant $\pi$|
|Fonction de valeur d'action|$Q^\pi(s, a)$|Retour espéré en faisant $a$ dans $s$, puis en suivant $\pi$|
|Épisode / trajectoire|$\tau$|Séquence d'états, d'actions et de récompenses|

Objectif : trouver la politique qui maximise le retour espéré.

## Cadre formel : le MDP

Le problème est modélisé par un **Processus de Décision Markovien** $(\mathcal{S}, \mathcal{A}, P, R, \gamma)$, où l'état suivant ne dépend que de l'état et de l'action courants. Les fonctions de valeur vérifient l'**équation de Bellman**, base de presque tous les algorithmes.

→ Voir la note _Bellman_.

## Deux dilemmes à connaître

**Exploration / exploitation** : faut-il jouer ce qui semble le mieux aujourd'hui ou tester autre chose pour apprendre ? Le cas le plus simple est le bandit.

→ Voir la note [[Bandits]].

**On-policy / off-policy** : cette distinction repose sur deux politiques, qui peuvent être identiques ou non.

- La **politique de comportement** (*behavior policy*) est celle qui agit dans l'environnement et génère les données.
- La **politique cible** (*target policy*) est celle qu'on cherche à apprendre et à améliorer.

|                                    | On-policy                                              | Off-policy                                                                                 |
| ---------------------------------- | ------------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| Politique de comportement vs cible | Identiques                                             | Différentes                                                                                |
| Données utilisées                  | Produites par la politique courante                    | Produites par n'importe quelle politique (anciennes versions, autre agent, démonstrations) |
| Réutilisation des données          | Limitée : il faut recollecter après chaque mise à jour | Forte : *replay buffer*                                                                    |
| Efficacité en données              | Faible                                                 | Meilleure                                                                                  |
| Stabilité                          | Plutôt bonne                                           | Plus délicate                                                                              |
| Exemples                           | SARSA, A2C, PPO                                        | Q-learning, DQN, DDPG, TD3, SAC                                                            |

**Exemple avec SARSA et Q-learning** : dans les deux cas, l'agent explore en jouant par exemple avec une politique ε-greedy.
- [[SARSA]] met à jour $Q$ avec l'action $a'$ réellement choisie ensuite, donc il évalue la politique qu'il suit, exploration comprise (cible : $r + \gamma Q(s', a')$).
- [[Q-learning]] met à jour $Q$ avec la meilleure action possible, quelle que soit celle réellement jouée, donc il apprend la politique optimale (purement gloutonne) tout en explorant avec une autre (cible : $r + \gamma \max_{a'} Q(s', a')$).

**Pourquoi c'est important** :
- L'off-policy permet de **réutiliser** les données passées (replay buffer) ou d'apprendre à partir de données déjà existantes, ce qui est précieux quand l'interaction avec l'environnement coûte cher.
- L'on-policy est souvent plus **stable** et plus simple, mais gaspille les données : dès que la politique change, les anciennes données ne correspondent plus à la politique courante.

**Cas de PPO** : il est on-policy, mais il réutilise les mêmes données pendant plusieurs epochs, alors que la politique change légèrement à chaque mise à jour. Le ratio de probabilités $r_t(\theta)$ corrige cet écart, et le clipping empêche la politique de trop s'éloigner de celle qui a collecté les données. On peut donc le voir comme « presque on-policy ».

## Carte des algorithmes

- **Bandits** : pas d'état qui évolue, l'action n'influence que la récompense immédiate (ε-greedy, UCB, Thompson Sampling, LinUCB).
- **Model-based** : l'agent utilise ou apprend un modèle de l'environnement (Value Iteration, Policy Iteration, Dyna, MuZero).
- **Model-free** : l'agent apprend directement à partir de l'expérience.
    - **Value-based** : on apprend $Q(s,a)$ et la politique en découle (Q-learning, SARSA, DQN).
    - **Policy-based** : on apprend directement la politique (REINFORCE).
    - **Actor-Critic** : on combine une politique (Actor) et une fonction de valeur (Critic) (A2C, PPO, DDPG, TD3, SAC).

|Algorithme|Famille|Type|Actions|
|---|---|---|---|
|Q-learning|Value-based|Off-policy|Discrètes|
|SARSA|Value-based|On-policy|Discrètes|
|DQN|Value-based|Off-policy|Discrètes|
|REINFORCE|Policy Gradient|On-policy|Discrètes ou continues|
|A2C|Actor-Critic|On-policy|Discrètes ou continues|
|PPO|Actor-Critic|On-policy|Discrètes ou continues|
|DDPG / TD3|Actor-Critic|Off-policy|Continues|
|SAC|Actor-Critic|Off-policy|Continues|

→ Voir la note _PPO_.

## Progression conseillée

1. Bandits (exploration / exploitation)
2. MDP et équation de Bellman
3. Q-learning et SARSA (méthodes tabulaires)
4. DQN (passage aux réseaux de neurones)
5. Policy Gradient (REINFORCE)
6. Actor-Critic, puis PPO

## Outils et références

- **Gymnasium** : bibliothèque d'environnements (CarRacing, CartPole, etc.).
- **Stable-Baselines3** : implémentations prêtes à l'emploi des principaux algorithmes.
- **OpenAI Spinning Up** : documentation pédagogique sur le Deep RL.


## RL pour les LLM

Le RL est utilisé **après** le pré-entraînement (prédiction du token suivant) et le fine-tuning supervisé (SFT), pour aligner un modèle sur des préférences humaines ou améliorer ses capacités de raisonnement.

### Correspondance avec le vocabulaire RL

|Concept RL|Dans un LLM|
|---|---|
|Agent / politique $\pi_\theta$|Le LLM : distribution sur le prochain token|
|État $s_t$|Le prompt + les tokens déjà générés|
|Action $a_t$|Le prochain token (choisi dans le vocabulaire)|
|Épisode|La génération d'une réponse complète|
|Récompense|Un score donné à la fin de la réponse (reward model ou vérificateur)|

On peut aussi voir le problème comme un **bandit contextuel** : le prompt est le contexte, la réponse entière est l'action, et la récompense arrive une fois la réponse terminée.

### Pipeline classique

1. **Pré-entraînement** : apprendre le langage sur un très grand corpus.
2. **SFT** : fine-tuning supervisé sur des exemples de bonnes réponses.
3. **RL** : optimiser le modèle à partir d'un signal de récompense.

### Méthodes principales

|Méthode|Signal de récompense|Idée|
|---|---|---|
|**RLHF** (avec PPO)|Reward model entraîné sur des préférences humaines|Maximiser la récompense tout en restant proche du modèle de référence (pénalité KL)|
|**DPO**|Paires de réponses préférées / rejetées|Optimiser directement sur les préférences, sans reward model ni boucle RL|
|**RLAIF**|Préférences données par une IA|Remplacer le feedback humain par du feedback automatique|
|**RLVR**|Vérificateur automatique (réponse mathématique exacte, tests de code)|Récompense binaire fiable, sans reward model appris|
|**GRPO**|Reward model ou vérificateur|Variante de PPO **sans Critic** : on génère un groupe de réponses par prompt et l'Advantage est la récompense normalisée au sein du groupe|

L'objectif typique du RLHF, avec $\pi_{ref}$ le modèle avant RL et $\beta$ le poids de la pénalité :

$$ \max_\theta ; \mathbb{E}_{x,, y \sim \pi_\theta}\left[ r(x, y) \right] - \beta, D_{KL}\left(\pi_\theta ,|, \pi_{ref}\right) $$

### Particularités et difficultés

- **Espace d'actions énorme** : le vocabulaire fait des dizaines de milliers de tokens, et les séquences sont longues.
- **Récompense rare et tardive** : elle n'arrive qu'à la fin de la réponse, ce qui rend l'attribution du crédit difficile.
- **Reward hacking** : le modèle exploite les failles du reward model pour obtenir un bon score sans produire de meilleures réponses.
- **Dérive** : sans la pénalité KL, le modèle peut s'éloigner trop du modèle de référence et dégrader ses capacités.
- **Coût** : la génération de réponses est coûteuse, et il faut garder en mémoire plusieurs modèles (politique, référence, reward model, Critic pour PPO).

