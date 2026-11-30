---
title: Q-Learning
tags:
  - RL
  - Q-learning
date: 2026-11-29
publish: true
---
# Introduction

Le nom vient de la fonction **Q** (_Quality_) : $Q(s,a)$ mesure la « qualité » de l'action $a$ dans l'état $s$. Le « learning » désigne l'apprentissage de cette fonction.

Q-learning est un algorithme :
- **Value-based** et **model-free** : il apprend $Q(s,a)$ sans connaître les transitions de l'environnement, et la politique en découle.
- **De différence temporelle (TD)** : la mise à jour se fait à chaque pas, à partir de la récompense reçue et de l'estimation de la valeur suivante, sans attendre la fin de l'épisode.
- **Off-policy** : la politique qui joue pendant l'entraînement (politique de comportement) n'est pas celle qu'il apprend (politique cible, purement gloutonne). Il apprend donc la valeur de la **politique optimale**, même s'il explore.

## Différence avec SARSA

Les deux explorent (par exemple avec une politique $\epsilon$-greedy : la meilleure action le plus souvent, une action aléatoire avec probabilité $\epsilon$). Ils diffèrent par la cible de la mise à jour :
- **Q-learning** utilise la **meilleure valeur** $\max_{a'} Q(s_{t+1}, a')$, quelle que soit l'action réellement jouée ensuite, c'est du off-policy.
- **[[SARSA]]** utilise l'action $a_{t+1}$ **réellement jouée** ensuite, même si c'est une action d'exploration. Il apprend la valeur de la politique qu'il suit, exploration comprise : il est on-policy.

# Principe de la Q-table

Il n'y a pas de réseau de neurones : ce qu'on apprend est un **tableau**.
- Une **ligne** par état $s$, une **colonne** par action $a$.
- Chaque case contient $Q(s,a)$ : le retour espéré si l'on fait $a$ dans $s$, puis que l'on joue ensuite de façon optimale.
- Le tableau est initialisé à zéro.

À chaque pas, l'agent regarde la ligne de son état, choisit une action ($\epsilon$-greedy), joue, reçoit une récompense, puis corrige **uniquement la case** $Q(s_t, a_t)$ qu'il vient d'utiliser.

La **politique n'est pas stockée** : c'est la règle « lis la ligne et prends la meilleure valeur (avec un peu de hasard) ». Une fois l'apprentissage terminé, il ne reste que la Q-table, et on agit en prenant l'action de plus grande valeur, sans exploration.

# Formule

$$ Q(s_t, a_t) \leftarrow Q(s_t, a_t) + \alpha\left[ r_t + \gamma \max_{a'} Q(s_{t+1}, a') - Q(s_t, a_t) \right] $$

|Symbole|Signification|
|---|---|
|$Q(s_t, a_t)$|Estimation actuelle de la valeur de l'action $a_t$ dans l'état $s_t$|
|$\alpha$|Taux d'apprentissage : de combien on corrige l'estimation|
|$r_t$|Récompense reçue après avoir joué $a_t$|
|$\gamma$|Facteur d'actualisation : poids du futur|
|$\max_{a'} Q(s_{t+1}, a')$|Valeur de la **meilleure action** possible dans $s_{t+1}$, qu'elle soit ou non jouée ensuite|
|$r_t + \gamma \max_{a'} Q(s_{t+1}, a')$|La **cible TD**|
|$\delta_t$ = cible $- Q(s_t, a_t)$|L'**erreur TD** : si elle est positive, le résultat est meilleur que prévu et on augmente $Q$ ; sinon on le diminue|
|Pour comparer, la formule de SARSA ne change que la cible : $r_t + \gamma Q(s_{t+1}, a_{t+1})$.||

# Algorithme

```text
Initialiser Q(s, a) à 0

Pour chaque épisode :
    Initialiser s

    Tant que s n'est pas terminal :
        Choisir a depuis s avec la politique ε-greedy basée sur Q
        Jouer a, observer r et s'
        Q(s, a) ← Q(s, a) + α [ r + γ max_a' Q(s', a') − Q(s, a) ]
        s ← s'
```

Contrairement à SARSA, on n'a pas besoin de choisir $a'$ avant la mise à jour : le $\max$ ne dépend pas de l'action qui sera réellement jouée. C'est ce qui rend l'algorithme off-policy.

# Exemple : le _cliff walking_

L'agent doit aller de A à B en longeant une falaise (tomber donne une très grosse pénalité).

- **Q-learning** apprend le chemin optimal, au bord de la falaise, mais tombe parfois pendant l'entraînement à cause de l'exploration.
- **SARSA** tient compte du risque d'un pas aléatoire près du bord et apprend un chemin **plus prudent**.

# Cas d'utilisation et limites

## Cas d'utilisation

- **Petits problèmes discrets** : GridWorld, FrozenLake, Taxi, ou un système avec quelques dizaines d'états (gestion de stock simplifiée, routage dans un petit réseau).
- Quand on veut la **politique optimale** et que les erreurs d'exploration pendant l'apprentissage ne sont pas coûteuses (simulateur, par exemple).
- Quand on peut **réutiliser des données** : l'off-policy permet d'apprendre à partir d'expériences produites par une autre politique (anciennes expériences, démonstrations).
- **Prototype rapide ou système embarqué léger** : pas de GPU, convergence bien comprise dans le cas tabulaire.

## Limites

- **États et actions discrets et peu nombreux** : il faut une case par couple (état, action). Pour des images (CarRacing) ou des actions continues, on passe à un réseau de neurones : c'est le principe de DQN, qui reprend la cible du Q-learning.
- **Pas de généralisation** : chaque case est apprise séparément, ce qui est lent si l'espace d'états est grand.
- **Biais de surestimation** : le $\max$ sur des estimations bruitées tend à surestimer les valeurs. C'est ce que corrige le Double Q-learning.
- **Moins prudent pendant l'apprentissage** : comme il ignore les actions d'exploration dans sa cible, il peut choisir des chemins risqués (cf. cliff walking).
- **Hyperparamètres à régler** ($\epsilon$, $\alpha$, $\gamma$) : la convergence vers $Q^*$ demande que chaque couple (état, action) soit visité un très grand nombre de fois et que $\alpha$ diminue convenablement.

# Sources

[Wikipédia Q learning](https://en.wikipedia.org/wiki/Q-learning)
[Reinforcement Learning Book](http://www.incompleteideas.net/book/RLbook2018.pdf)