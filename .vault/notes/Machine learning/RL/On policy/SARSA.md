---
title: SARSA
tags:
  - RL
  - sarsa
  - temporal-difference
date: 2026-11-29
publish: true
---
# Introduction

Le nom vient de **S**tate-**A**ction-**R**eward-**S**tate-**A**ction : les cinq éléments $(s_t, a_t, r_t, s_{t+1}, a_{t+1})$ utilisés pour chaque mise à jour.

SARSA est un algorithme :
- **Value-based** et **model-free** : il apprend $Q(s,a)$ sans connaître les transitions de l'environnement, et la politique en découle.
- **De différence temporelle (TD)** : la mise à jour se fait à chaque pas, à partir de la récompense reçue et de l'estimation de la valeur suivante, sans attendre la fin de l'épisode.
- **On-policy** : la politique apprise par l'agent est exactement celle utilisée pendant l'entraînement. Il évalue donc sa façon de jouer réelle, **exploration comprise**.

## Différence avec Q-learning

Les deux explorent (par exemple avec une politique $\epsilon$-greedy : la meilleure action le plus souvent, une action aléatoire avec probabilité $\epsilon$). Ils diffèrent par la cible de la mise à jour :
- **SARSA** utilise l'action $a_{t+1}$ **réellement jouée** ensuite, même si c'est une action d'exploration, c'est du on-policy.
- **[[Q-learning]]** utilise la **meilleure valeur** $\max_{a'} Q(s_{t+1}, a')$, quelle que soit l'action réellement jouée. Il apprend une politique purement gloutonne tout en explorant : il est off-policy.

# Principe de la Q-table

Il n'y a pas de réseau de neurones : ce qu'on apprend est un **tableau**.
- Une **ligne** par état $s$, une **colonne** par action $a$.
- Chaque case contient $Q(s,a)$ : le retour espéré si l'on fait $a$ dans $s$, puis que l'on suit la politique.
- Le tableau est initialisé à zéro.

À chaque pas, l'agent regarde la ligne de son état, choisit une action ($\epsilon$-greedy), joue, reçoit une récompense, puis corrige **uniquement la case** $Q(s_t, a_t)$ qu'il vient d'utiliser.

La **politique n'est pas stockée** : c'est la règle « lis la ligne et prends la meilleure valeur (avec un peu de hasard) ». Une fois l'apprentissage terminé, il ne reste que la Q-table, et on agit en prenant l'action de plus grande valeur, sans exploration.

# Formule

$$ Q(s_t, a_t) \leftarrow Q(s_t, a_t) + \alpha\left[ r_t + \gamma, Q(s_{t+1}, a_{t+1}) - Q(s_t, a_t) \right] $$

|Symbole|Signification|
|---|---|
|$Q(s_t, a_t)$|Estimation actuelle de la valeur de l'action $a_t$ dans l'état $s_t$|
|$\alpha$|Taux d'apprentissage : de combien on corrige l'estimation|
|$r_t$|Récompense reçue après avoir joué $a_t$|
|$\gamma$|Facteur d'actualisation : poids du futur|
|$a_{t+1}$|Action **réellement choisie** dans $s_{t+1}$ (exploration comprise)|
|$r_t + \gamma Q(s_{t+1}, a_{t+1})$|La **cible TD**|
|$\delta_t$ = cible $- Q(s_t, a_t)$|L'**erreur TD** : si elle est positive, le résultat est meilleur que prévu et on augmente $Q$ ; sinon on le diminue|
Pour comparer, la formule de Q-learning ne change que la cible : $r_t + \gamma \max_{a'} Q(s_{t+1}, a')$.
# Algorithme

```text
Initialiser Q(s, a) à 0

Pour chaque épisode :
    Initialiser s
    Choisir a depuis s avec la politique ε-greedy basée sur Q

    Tant que s n'est pas terminal :
        Jouer a, observer r et s'
        Choisir a' depuis s' avec la politique ε-greedy basée sur Q
        Q(s, a) ← Q(s, a) + α [ r + γ Q(s', a') − Q(s, a) ]
        s ← s'
        a ← a'
```

L'action $a'$ est choisie **avant** la mise à jour et sera réellement jouée au pas suivant : c'est ce qui rend l'algorithme on-policy.
# Exemple : le _cliff walking_

L'agent doit aller de A à B en longeant une falaise (tomber donne une très grosse pénalité).

- **Q-learning** apprend le chemin optimal, au bord de la falaise, mais tombe parfois pendant l'entraînement à cause de l'exploration.
- **SARSA** tient compte du risque d'un pas aléatoire près du bord et apprend un chemin **plus prudent**.
# Cas d'utilisation et limites

## Cas d'utilisation

- **Petits problèmes discrets** : GridWorld, FrozenLake, Taxi, ou un système avec quelques dizaines d'états (gestion de stock simplifiée, routage dans un petit réseau).
- Quand une **mauvaise action pendant l'apprentissage est coûteuse** : SARSA, plus prudent, est préféré à Q-learning.
- Quand il faut **inspecter** ce qui a été appris : on peut lire la Q-table.
- **Prototype rapide ou système embarqué léger** : pas de GPU, convergence bien comprise dans le cas tabulaire.

## Limites

- **États et actions discrets et peu nombreux** : il faut une case par couple (état, action). Pour des images (CarRacing) ou des actions continues, on passe à un réseau de neurones (DQN, PPO, SAC).
- **Pas de généralisation** : chaque case est apprise séparément, ce qui est lent si l'espace d'états est grand.
- **Faible efficacité en données** : étant on-policy, il ne peut pas réutiliser d'anciennes expériences (pas de replay buffer).
- **Hyperparamètres à régler** ($\epsilon$, $\alpha$, $\gamma$) : SARSA converge vers la politique optimale seulement si $\epsilon$ diminue avec le temps ; avec un $\epsilon$ fixe, il converge vers la meilleure politique $\epsilon$-greedy.

# Sources

[Wikipédia Sarsa](https://en.wikipedia.org/wiki/State%E2%80%93action%E2%80%93reward%E2%80%93state%E2%80%93action)
[Reinforcement Learning Book](http://www.incompleteideas.net/book/RLbook2018.pdf)