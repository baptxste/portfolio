---
title: Equation de Bellman
tags:
  - RL
  - Bellman
date: 2026-11-29
publish: true
---
# L'équation de Bellman

## 1. Idée générale

En apprentissage par renforcement, un agent doit prendre une **suite de décisions** pour maximiser ses récompenses sur le long terme. Problème : une action qui rapporte beaucoup maintenant peut être mauvaise plus tard.

L'équation de Bellman résout cette difficulté grâce à une idée récursive : la valeur d'un état est égale à la récompense immédiate plus la valeur (actualisée) de l'état suivant. On remplace ainsi un problème sur tout l'avenir par un problème à **un seul pas**.

Elle est à la base de presque tous les algorithmes d'apprentissage par renforcement (Q-learning, DQN, A2C, PPO via le critique, etc.).

---

## 2. Cadre : Processus de Décision Markovien (MDP)

À chaque pas de temps, l'agent observe un état $s$, choisit une action $a$, reçoit une récompense $r$ et l'environnement passe dans un nouvel état $s'$. Un MDP formalise cette boucle avec le tuple $(\mathcal{S}, \mathcal{A}, P, R, \gamma)$ :

|Élément|Signification|
|---|---|
|$\mathcal{S}$|Ensemble des états possibles|
|$\mathcal{A}$|Ensemble des actions possibles|
|$P(s' \mid s, a)$|Probabilité de transition : probabilité d'arriver dans l'état $s'$ en choisissant l'action $a$ dans l'état $s$|
|$R(s, a, s')$|Récompense reçue lors de la transition de $s$ vers $s'$ avec l'action $a$|
|$\gamma \in [0, 1]$|Facteur d'actualisation|

> **Propriété de Markov** : l'état présent contient toute l'information utile ; le futur ne dépend pas de l'historique passé. C'est ce qui rend la récursion de Bellman possible.

---
## 3. Le retour

Le **retour** à l'instant $t$ est la somme des récompenses futures actualisées :

$$ G_t = r_t + \gamma r_{t+1} + \gamma^2 r_{t+2} + \dots = \sum_{k=0}^{\infty} \gamma^k r_{t+k} $$
Il vérifie une relation récursive, qui est le point de départ de Bellman :

$$ G_t = r_t + \gamma G_{t+1} $$
> Avec $\gamma < 1$, la somme reste finie et les récompenses proches comptent plus que les lointaines.

---
## 4. Équations de Bellman d'espérance

Elles **évaluent** une politique $\pi$ donnée (« que vaut cette façon de jouer ? »). Par définition, $V^\pi(s) = \mathbb{E}_\pi[G_t \mid s_t = s]$ ; en y injectant $G_t = r_t + \gamma G_{t+1}$, on obtient la forme récursive.

### 4.1. Fonction de valeur d'état $V^\pi$

$$ V^\pi(s) = \mathbb{E}_\pi\left[ r_t + \gamma V^\pi(s_{t+1}) \mid s_t = s \right] $$
Forme développée :

$$ V^\pi(s) = \sum_{a} \pi(a \mid s) \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma V^\pi(s') \right] $$
Lecture, de l'extérieur vers l'intérieur :

- $\sum_a \pi(a \mid s)$ : moyenne sur les actions que la politique peut choisir dans $s$ ;
- $\sum_{s'} P(s' \mid s, a)$ : pour chaque action, moyenne sur les états suivants possibles (l'environnement peut être aléatoire) ;
- $R(s, a, s') + \gamma V^\pi(s')$ : récompense immédiate + valeur actualisée de l'état atteint.

Écrite pour chaque état, cette équation donne un système de $|\mathcal{S}|$ équations linéaires, que l'on résout par itérations successives (c'est l'**évaluation de politique**).

### 4.2. Fonction de valeur d'action $Q^\pi$

$$ Q^\pi(s, a) = \mathbb{E}\left[ r_t + \gamma Q^\pi(s_{t+1}, a_{t+1}) \mid s_t = s, a_t = a \right] $$

Forme développée :

$$ Q^\pi(s, a) = \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma \sum_{a'} \pi(a' \mid s') Q^\pi(s', a') \right] $$

Même idée que pour $V^\pi$, sauf que la première action $a$ est **imposée** : la politique ne décide qu'à partir de l'état suivant $s'$. Le terme $\sum_{a'} \pi(a' \mid s') Q^\pi(s', a')$ est justement la valeur de $s'$ sous $\pi$.

### 4.3. Lien entre $V^\pi$ et $Q^\pi$

$$ V^\pi(s) = \sum_{a} \pi(a \mid s), Q^\pi(s, a) $$
$V^\pi$ est la moyenne des $Q^\pi$ pondérée par la politique. En l'injectant dans 4.2, on obtient une forme plus compacte de $Q^\pi$ :

$$ Q^\pi(s, a) = \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma V^\pi(s') \right] $$
---

## 5. Équations de Bellman d'optimalité

Elles caractérisent la **meilleure politique possible** $\pi^*$. La différence avec la section 4 : on ne fait plus la moyenne sur les actions de $\pi$, on prend la **meilleure** ($\max$).

### 5.1. Valeur d'état optimale

$$ V^*(s) = \max_{a} \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma V^*(s') \right] $$
### 5.2. Valeur d'action optimale

$$ Q^*(s, a) = \sum_{s'} P(s' \mid s, a)\left[ R(s, a, s') + \gamma \max_{a'} Q^*(s', a') \right] $$

C'est cette dernière équation qui est approchée par **Q-learning** et **DQN**. Une fois $Q^*$ connue, la politique optimale s'en déduit : $\pi^*(s) = \arg\max_a Q^*(s, a)$.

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

## 7. Cas déterministe simplifié

Si l'environnement est déterministe, $P(s' \mid s, a) = 1$ pour un unique $s'$, et les équations deviennent :

$$V^*(s) = \max_a \left[ r(s, a) + \gamma V^*(s'(s, a)) \right]$$
$$ Q^*(s, a) = r(s, a) + \gamma \max_{a'} Q^*(s', a') $$

---

## 8. Lien avec les algorithmes

Ces équations sont des **points fixes** : la solution est la valeur qui ne change plus quand on réapplique l'équation. Les algorithmes consistent à s'en rapprocher, soit avec le modèle $P$ (programmation dynamique), soit à partir d'échantillons d'interaction quand $P$ est inconnue.

|Algorithme|Utilisation de Bellman|
|---|---|
|Value Iteration|Applique itérativement l'équation d'optimalité sur $V$|
|Policy Iteration|Alterne évaluation (Bellman d'espérance) et amélioration de la politique|
|Q-learning / DQN|Approche l'équation d'optimalité sur $Q$ à partir d'échantillons|
|A2C / PPO|Le critique $V_\phi$ est entraîné avec une cible de type Bellman ; l'erreur TD $\delta_t = r_t + \gamma V(s_{t+1}) - V(s_t)$ en est directement issue|

> **Erreur TD** : écart entre la valeur prédite $V(s_t)$ et la cible de Bellman $r_t + \gamma V(s_{t+1})$. Quand elle tend vers 0, l'équation est vérifiée.

# Sources

[Datacamp](https://www.datacamp.com/fr/tutorial/bellman-equation-reinforcement-learning) 
[Reinforcement Learning Book](http://www.incompleteideas.net/book/RLbook2018.pdf)