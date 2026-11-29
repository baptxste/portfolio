---
title: Equation de Bellaman
tags:
  - RL
  - Bellman
date: 2026-11-29
publish: true
---
# L'équation de Bellman

## 1. Idée générale

L'équation de Bellman exprime une idée récursive : la valeur d'un état est égale à la récompense immédiate plus la valeur (actualisée) de l'état suivant.

Elle est à la base de presque tous les algorithmes de d'apprentissage par renforcement (Q-learning, DQN, A2C, PPO via le critique, etc.).

---

## 2. Cadre : Processus de Décision Markovien (MDP)

Un MDP est défini par le tuple $(\mathcal{S}, \mathcal{A}, P, R, \gamma)$ :

| Élément             | Signification                                                                                                  |
| ------------------- | -------------------------------------------------------------------------------------------------------------- |
| $\mathcal{S}$       | Ensemble des états possibles                                                                                   |
| $\mathcal{A}$       | Ensemble des actions possibles                                                                                 |
| $P(s' \mid s, a)$   | Probabilité de transition : probabilité d'arriver dans l'état $s'$ en choisissant l'action $a$ dans l'état $s$ |
| $R(s, a, s')$       | Récompense reçue lors de la transition de $s$ vers $s'$ avec l'action $a$                                      |
| $\gamma \in [0, 1]$ | Facteur d'actualisation                                                                                        |

---

## 3. Le retour

Le **retour** à l'instant $t$ est la somme des récompenses futures actualisées :

$$ G_t = r_t + \gamma r_{t+1} + \gamma^2 r_{t+2} + \dots = \sum_{k=0}^{\infty} \gamma^k r_{t+k} $$

Il vérifie une relation récursive, qui est le point de départ de Bellman :

$$ G_t = r_t + \gamma G_{t+1} $$

---

## 4. Équations de Bellman d'espérance

Elles évaluent une politique $\pi$ donnée.

### 4.1. Fonction de valeur d'état $V^\pi$

$$ V^\pi(s) = \mathbb{E}_\pi\left[ r_t + \gamma V^\pi(s_{t+1}) \mid s_t = s \right] $$

Forme développée :

$$ V^\pi(s) = \sum_{a} \pi(a \mid s) \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma V^\pi(s') \right] $$

### 4.2. Fonction de valeur d'action $Q^\pi$

$$ Q^\pi(s, a) = \mathbb{E}\left[ r_t + \gamma Q^\pi(s_{t+1}, a_{t+1}) \mid s_t = s, a_t = a \right] $$

Forme développée :

$$ Q^\pi(s, a) = \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma \sum_{a'} \pi(a' \mid s') Q^\pi(s', a') \right] $$

### 4.3. Lien entre $V^\pi$ et $Q^\pi$

$$ V^\pi(s) = \sum_{a} \pi(a \mid s), Q^\pi(s, a) $$

---

## 5. Équations de Bellman d'optimalité

Elles caractérisent la **meilleure politique possible** $\pi^*$.

### 5.1. Valeur d'état optimale

$$ V^*(s) = \max_{a} \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma V^*(s') \right] $$

### 5.2. Valeur d'action optimale

$$ Q^*(s, a) = \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma \max_{a'} Q^*(s', a') \right] $$

C'est cette dernière équation qui est approchée par **Q-learning** et **DQN**.

---

## 6. Explication des paramètres

| Symbole                 | Nom                     | Rôle                                                                                                        |
| ----------------------- | ----------------------- | ----------------------------------------------------------------------------------------------------------- |
| $s, s_t$                | État                    | Situation courante de l'agent dans l'environnement                                                          |
| $s', s_{t+1}$           | État suivant            | État atteint après avoir exécuté l'action                                                                   |
| $a, a_t$                | Action                  | Décision prise par l'agent                                                                                  |
| $a'$                    | Action suivante         | Action choisie dans l'état suivant $s'$                                                                     |
| $\pi(a \mid s)$         | Politique               | Probabilité de choisir l'action $a$ dans l'état $s$                                                         |
| $\pi^*$                 | Politique optimale      | Politique qui maximise la valeur de tous les états                                                          |
| $P(s' \mid s, a)$       | Dynamique de transition | Probabilité de passer de $s$ à $s'$ en faisant $a$ ; elle décrit l'environnement                            |
| $R(s, a, s')$ ou $r_t$  | Récompense              | Signal immédiat renvoyé par l'environnement                                                                 |
| $\gamma$                | Facteur d'actualisation | Pondère l'importance du futur : $\gamma \approx 0$ rend l'agent myope, $\gamma \approx 1$ le rend prévoyant |
| $G_t$                   | Retour                  | Somme des récompenses futures actualisées à partir de $t$                                                   |
| $V^\pi(s)$              | Valeur d'état           | Retour espéré en partant de $s$ et en suivant $\pi$                                                         |
| $Q^\pi(s, a)$           | Valeur d'action         | Retour espéré en partant de $s$, en faisant $a$, puis en suivant $\pi$                                      |
| $V^*, Q^*$              | Valeurs optimales       | Valeurs obtenues avec la politique optimale                                                                 |
| $\mathbb{E}_\pi[\cdot]$ | Espérance               | Moyenne sur les actions choisies par $\pi$ et sur les transitions aléatoires de l'environnement             |
| $\max_a$                | Maximum                 | Choix de la meilleure action (dans les équations d'optimalité)                                              |

---

## 7. Exemple numérique

Supposons un état $s$ avec une seule action déterministe menant à $s'$, avec :

- récompense $r = 1$
- $\gamma = 0{,}9$
- $V(s') = 10$

Alors :

$$ V(s) = r + \gamma V(s') = 1 + 0{,}9 \times 10 = 10 $$

---

## 8. Cas déterministe simplifié

Si l'environnement est déterministe, $P(s' \mid s, a) = 1$ pour un unique $s'$, et les équations deviennent :

$$V^*(s) = \max_a \left[ r(s, a) + \gamma V^*(s'(s, a)) \right]$$

$$ Q^*(s, a) = r(s, a) + \gamma \max_{a'} Q^*(s', a') $$

---

## 9. Lien avec les algorithmes

| Algorithme       | Utilisation de Bellman                                                                                                                                |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------- |
| Value Iteration  | Applique itérativement l'équation d'optimalité sur $V$                                                                                                |
| Policy Iteration | Alterne évaluation (Bellman d'espérance) et amélioration de la politique                                                                              |
| Q-learning / DQN | Approche l'équation d'optimalité sur $Q$ à partir d'échantillons                                                                                      |
| A2C / PPO        | Le critique $V_\phi$ est entraîné avec une cible de type Bellman ; l'erreur TD $\delta_t = r_t + \gamma V(s_{t+1}) - V(s_t)$ en est directement issue |

# Sources 
[Datacamp](https://www.datacamp.com/fr/tutorial/bellman-equation-reinforcement-learning)
[Reinforcement Learning Book](http://www.incompleteideas.net/book/RLbook2018.pdf)