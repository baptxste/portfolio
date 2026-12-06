---
title: Proximal Policy Optimisation (PPO)
tags:
  - RL
  - PPO
date: 2026-12-06
publish: true
---
# PPO (Proximal Policy Optimization)

# 1. Introduction

PPO est un algorithme d'apprentissage par renforcement de la famille des méthodes **Policy Gradient**, généralement utilisé avec une architecture **Actor-Critic**.

Introduit par OpenAI en 2017, PPO cherche à apprendre une politique qui maximise les récompenses cumulées tout en évitant des mises à jour trop importantes de cette politique. Il est apprécié pour sa relative simplicité d'utilisation, sa stabilité pratique et sa polyvalence : il fonctionne avec des actions discrètes ou continues.

## 1.1. Pourquoi PPO ?

Dans une méthode de gradient de politique, on ajuste les paramètres de la politique pour augmenter la probabilité des actions qui semblent bénéfiques. Cependant, une mise à jour trop importante peut dégrader brutalement les performances de l'agent. PPO limite cet effet grâce à une fonction objectif dite **clipped surrogate objective**.

## 1.2. Vue d'ensemble

PPO assemble quatre idées, détaillées dans la suite de la note :

1. L'**acteur** choisit les actions et le **critique** estime la valeur des états (section 2).
2. On en déduit l'**Advantage** : une action a-t-elle été meilleure ou moins bonne que prévu ? (section 2)
3. Un **ratio** compare nouvelle et ancienne politique, et le **clipping** borne l'effet d'une mise à jour (section 3).
4. Le tout s'inscrit dans un **cycle** collecte → calcul → optimisation, répété jusqu'à convergence (section 4).

---

# 2. Les ingrédients de PPO

## 2.1. Rappel : formulation du problème

Un environnement de Reinforcement Learning contient notamment :

- Un **agent**, qui prend des décisions.
- Un **environnement**, avec lequel l'agent interagit.
- Un **état** $s_t$, observé à l'instant $t$.
- Une **action** $a_t$, choisie par l'agent.
- Une **récompense** $r_t$, renvoyée par l'environnement.
- Une **politique** $\pi_\theta$, qui détermine comment l'agent choisit ses actions.

L'objectif est de trouver les paramètres $\theta$ qui maximisent le retour espéré :

$$ J(\theta) = \mathbb{E}_{\tau \sim \pi_\theta}\left[\sum_{t=0}^{T}\gamma^t r_t\right] $$

Où $\tau$ est une trajectoire d'interactions, $T$ l'horizon de l'épisode et $\gamma \in [0, 1]$ le facteur d'actualisation, qui donne généralement plus de poids aux récompenses proches qu'aux récompenses lointaines.

## 2.2. Architecture Actor-Critic : acteur et critique

PPO est couramment implémenté avec une architecture **Actor-Critic**, composée de deux fonctions complémentaires.

**L'acteur** représente la politique $\pi_\theta(a \mid s)$. Il reçoit un état et produit une distribution de probabilité sur les actions possibles, dans laquelle une action est ensuite échantillonnée. Pour des actions continues, cette distribution est souvent gaussienne, avec des paramètres (moyenne, écart-type) fournis par le réseau.

**Le critique** estime la fonction de valeur d'état $V_\phi(s)$ : le retour futur attendu à partir d'un état, en suivant la politique considérée. Il permet de juger si les résultats observés sont meilleurs ou moins bons que prévu, ce qui sert à calculer l'**Advantage**.

|Composant|Rôle|Sortie|
|---|---|---|
|acteur|Apprendre la politique et choisir les actions|Distribution de probabilité sur les actions|
|critique|Estimer la valeur des états|Valeur $V_\phi(s)$|

L'acteur et le critique peuvent partager une partie de leur réseau neuronal ou utiliser des réseaux séparés, selon l'implémentation.

## 2.3. L'Advantage

L'Advantage mesure si une action a été meilleure ou moins bonne que ce que le critique prévoyait en moyenne pour l'état considéré :

$$ A^\pi(s_t, a_t) = Q^\pi(s_t, a_t) - V^\pi(s_t) $$

Où $Q^\pi(s, a)$ est le retour attendu après avoir choisi l'action $a$ dans l'état $s$, et $V^\pi(s)$ le retour attendu à partir de $s$ en suivant la politique.

|Advantage|Signification|Effet recherché sur l'acteur|
|---|---|---|
|$A > 0$|Action meilleure que prévu|Augmenter sa probabilité|
|$A < 0$|Action moins bonne que prévu|Diminuer sa probabilité|
|$A \approx 0$|Résultat proche de la valeur attendue|Peu de changement|

En pratique, on n'estime pas $Q^\pi$ directement : l'Advantage est estimé par GAE (section suivante), à partir des valeurs du critique.

## 2.4. Estimation de l'Advantage par GAE

PPO utilise souvent **GAE (Generalized Advantage Estimation)**. On calcule d'abord l'erreur de différence temporelle (_Temporal Difference Error_) :

$$ \delta_t = r_t + \gamma V_\phi(s_{t+1}) - V_\phi(s_t) $$

Pour un état terminal, la valeur de l'état suivant est généralement considérée comme nulle. En pratique, les implémentations doivent aussi gérer correctement les fins de trajectoire et les troncatures.

L'estimation GAE de l'Advantage est ensuite :

$$ \hat{A}_t^{GAE(\gamma,\lambda)} = \sum_{l=0}^{\infty} (\gamma\lambda)^l , \delta_{t+l} $$

Le paramètre $\lambda$ règle le compromis biais-variance :

- $\lambda = 0$ : GAE se réduit à l'erreur TD à une étape. La variance est plus faible, mais le biais peut être plus élevé.
- $\lambda$ proche de 1 : davantage d'erreurs temporelles futures contribuent à l'estimation. Cela réduit certains biais, mais augmente la variance.

Une valeur fréquemment utilisée est `gae_lambda = 0,95`.

---

# 3. Le mécanisme central : limiter les mises à jour

Les ingrédients de la section 2 disent **dans quel sens** modifier la politique (selon le signe de l'Advantage). PPO ajoute un mécanisme qui contrôle **de combien** la modifier.

## 3.1. Le ratio de probabilités

PPO compare la probabilité d'une action sous la nouvelle politique à sa probabilité sous l'ancienne :

$$ r_t(\theta) = \frac{\pi_\theta(a_t \mid s_t)}{\pi_{\theta_{\mathrm{old}}}(a_t \mid s_t)} $$

Où $\pi_\theta$ est la nouvelle politique et $\pi_{\theta_{\mathrm{old}}}$ celle qui a servi à collecter les expériences.

|Ratio|Signification|
|---|---|
|$r = 1$|La probabilité de l'action n'a pas changé|
|$r > 1$|L'action est devenue plus probable|
|$r < 1$|L'action est devenue moins probable|

**Exemple.** Si l'ancienne politique attribue une probabilité de 0,2 à une action et la nouvelle 0,3, alors $r_t(\theta) = 0{,}3 / 0{,}2 = 1{,}5$ : l'action est 1,5 fois plus probable (+50 % en relatif).

Le ratio ne dit pas, à lui seul, si cette évolution est souhaitable : il faut le combiner avec l'Advantage.

## 3.2. Le Clipped Surrogate Objective

C'est le mécanisme le plus caractéristique de PPO. Il améliore la politique sans encourager des changements excessifs de ses probabilités d'action :

$$ L^{CLIP}(\theta) = \mathbb{E}_t\left[ \min\left( r_t(\theta)A_t,; \operatorname{clip}\left(r_t(\theta), 1-\epsilon, 1+\epsilon\right)A_t \right) \right] $$

Où $A_t$ est l'Advantage estimé, $\epsilon$ le paramètre de clipping et $\operatorname{clip}(x, a, b)$ limite $x$ à l'intervalle $[a, b]$. Une valeur courante est $\epsilon = 0{,}2$, ce qui limite le ratio à $[0{,}8;\ 1{,}2]$.

**Quand le clipping agit-il ?**

|Advantage|Ratio|Effet sur l'objectif|
|---|---|---|
|$A > 0$|$r > 1+\epsilon$|Objectif plafonné : plus d'incitation à augmenter encore la probabilité|
|$A < 0$|$r < 1-\epsilon$|Objectif plafonné : plus d'incitation à la diminuer encore|
|Autres cas|-|Pas de plafond : le terme non clippé reste actif et continue de corriger|

**Exemple.** Avec une ancienne probabilité de $0{,}2$, une nouvelle de $0{,}5$, $A = 2$ et $\epsilon = 0{,}2$ :

- Ratio : $r = 0{,}5 / 0{,}2 = 2{,}5$.
- Branche non clippée : $rA = 2{,}5 \times 2 = 5$.
- Branche clippée : $\operatorname{clip}(2{,}5;\ 0{,}8;\ 1{,}2) \times 2 = 1{,}2 \times 2 = 2{,}4$.
- L'objectif prend le minimum : $\min(5;\ 2{,}4) = 2{,}4$.

Le clipping limite donc l'intérêt, dans l'objectif, d'une augmentation trop importante de la probabilité d'une action avantageuse.

> **Attention :** le clipping ne bloque pas directement toutes les mises à jour des paramètres du réseau et ne garantit pas à lui seul une distance maximale entre les deux politiques. Il limite la contribution de certains changements de probabilités dans l'objectif d'optimisation.

## 3.3. Fonction de perte totale

L'apprentissage combine trois termes.

**Objectif de l'acteur** : l'objectif _clipped_ $L^{CLIP}(\theta)$. Il augmente la probabilité des actions avantageuses et réduit celle des actions désavantageuses, tout en limitant les changements excessifs.

**Perte du critique** : une erreur quadratique entre la valeur prédite et une cible.

$$ L^{VF}(\phi) = \mathbb{E}_t\left[\left(V_\phi(s_t) - V_t^{target}\right)^2\right] $$

$V^{target}$ est une cible de valeur (le retour estimé), souvent construite à partir de l'Advantage estimé et de la valeur de l'état : $V_t^{target} = \hat{A}_t + V_\phi(s_t)$.

**Bonus d'entropie** : l'entropie mesure l'incertitude (la dispersion) de la politique. Pour une distribution discrète :

$$ H(\pi_\theta(\cdot \mid s)) = -\sum_a \pi_\theta(a \mid s)\log \pi_\theta(a \mid s) $$

Ce bonus encourage l'exploration en évitant que la politique devienne trop vite déterministe.

**Objectif global**, avec une convention de maximisation :

$$ L^{TOTAL} = L^{CLIP} - c_1 L^{VF} + c_2 H(\pi_\theta) $$

Où $c_1$ et $c_2$ pondèrent les différents termes.

> **Convention importante :** de nombreuses bibliothèques minimisent une fonction de perte. Elles utilisent donc des signes inversés par rapport à cette écriture de maximisation.

---

# 4. L'algorithme en pratique

## 4.1. Cycle d'apprentissage

PPO répète le cycle suivant :

1. **Collecte des expériences**
    - L'agent interagit avec l'environnement en utilisant sa politique actuelle.
    - Il enregistre les états, actions, récompenses, états suivants et probabilités des actions.
2. **Calcul des retours et des avantages**
    - Le critique estime les valeurs des états.
    - PPO calcule les retours cibles et les estimations d'Advantage, souvent avec GAE.
3. **Optimisation de la politique**
    - PPO compare la nouvelle politique à celle qui a servi à collecter les données (ratio).
    - Il optimise la fonction objectif _clipped_ sur plusieurs mini-batchs et plusieurs epochs.
4. **Nouvelle collecte**
    - Les données utilisées sont remplacées par une nouvelle collecte réalisée avec la politique mise à jour.

PPO est une méthode **On-policy** : les expériences utilisées pour une mise à jour sont collectées avec la politique courante (ou l'ancienne politique de cette itération). Elles peuvent être réutilisées pendant plusieurs epochs, mais ne constituent pas un grand historique réutilisé indéfiniment comme dans les méthodes **Off-policy** telles que DQN ou SAC.

## 4.2. Pseudocode

```text
Initialiser les paramètres de l'acteur et du critique

Pour chaque itération :

    1. Collecter des expériences avec la politique courante

       Pour chaque étape :
           Observer l'état s
           Choisir une action a avec l'acteur
           Exécuter l'action dans l'environnement
           Récupérer la récompense r et l'état suivant
           Stocker l'expérience et la probabilité de l'action

    2. Calculer les valeurs des états avec le critique

    3. Calculer les retours et les avantages avec GAE

    4. Pour plusieurs epochs :

       Mélanger les expériences et les diviser en mini-batchs

       Pour chaque mini-batch :
           Calculer le ratio de probabilités
           Calculer l'objectif clipped de l'acteur
           Calculer la perte du critique
           Calculer le bonus d'entropie
           Mettre à jour les paramètres de l'acteur et du critique

    5. Collecter de nouvelles expériences avec la politique mise à jour
```

## 4.3. Hyperparamètres importants

Les valeurs ci-dessous sont des points de départ courants, pas des paramètres garantis optimaux.

|Hyperparamètre|Rôle|Valeur indicative|
|---|---|---|
|`learning_rate`|Taux d'apprentissage|0.0003|
|`gamma`|Facteur d'actualisation|0.99|
|`gae_lambda`|Paramètre GAE|0.95|
|`clip_range`|Limite de clipping ($\epsilon$)|0.2|
|`n_steps`|Nombre d'étapes collectées par environnement avant une mise à jour|2048|
|`batch_size`|Taille des mini-batchs|64|
|`n_epochs`|Nombre de passes d'optimisation|10|
|`ent_coef`|Coefficient du bonus d'entropie|0.0 à 0.01|

Les bons réglages dépendent notamment de l'architecture du réseau, du prétraitement des observations, du nombre d'environnements parallèles et du budget d'entraînement.

---

# 5. Bilan

## 5.1. Avantages et limites

**Avantages**

- Algorithme relativement simple à mettre en œuvre.
- Fonctionne avec des actions discrètes et continues.
- Combine collecte d'expériences et plusieurs passes d'optimisation.
- Le clipping contribue à rendre les mises à jour plus prudentes.
- Large utilisation dans les environnements simulés et les tâches de contrôle.

**Limites**

- Méthode On-policy : les données deviennent rapidement moins adaptées lorsque la politique change.
- Peut nécessiter beaucoup d'interactions avec l'environnement.
- Les performances dépendent des hyperparamètres et du prétraitement.
- Le clipping ne garantit pas à lui seul la stabilité ou la convergence.
- L'apprentissage à partir d'images peut être coûteux en calcul.

## 5.2. Comparaison avec d'autres algorithmes

|Algorithme|Famille|Type|Caractéristique|
|---|---|---|---|
|REINFORCE|Policy Gradient|On-policy|Optimise directement la politique, sans critique obligatoire|
|A2C|Actor-Critic|On-policy|Utilise un critique pour estimer l'Advantage|
|PPO|Actor-Critic / Policy Gradient|On-policy|Utilise un objectif _clipped_|
|DQN|Value-based|Off-policy|Apprend une fonction Q pour des actions discrètes|
|DDPG|Actor-Critic|Off-policy|Contrôle continu déterministe|
|TD3|Actor-Critic|Off-policy|Variante améliorée de DDPG|
|SAC|Actor-Critic|Off-policy|Contrôle continu avec objectif de maximum d'entropie|

## 5.3. Ce qu'il faut retenir

- **Famille :** Policy Gradient, avec une architecture Actor-Critic.
- **Type :** On-policy, avec une politique généralement stochastique.
- **Objectif :** améliorer la politique sans encourager des changements trop importants à chaque mise à jour.
- **Applications :** robotique, contrôle continu, environnements simulés et jeux.

Les trois mécanismes à maîtriser en priorité :

1. **Le ratio** $r_t(\theta)$ : compare les probabilités d'une action entre l'ancienne et la nouvelle politique.
2. **Le Clipped Surrogate Objective** : limite l'incitation à effectuer des changements trop importants.
3. **Le GAE** : fournit une estimation de l'Advantage en contrôlant le compromis biais-variance.

---

# Sources

[OpenAI paper, Proximal Policy Optimization Algorithms](https://arxiv.org/pdf/1707.06347) 
[ICLR détails d'implémentation](https://iclr-blog-track.github.io/2022/03/25/ppo-implementation-details/)