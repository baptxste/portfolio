---
title: Proximal Policy Optimisation (PPO)
tags:
  - RL
  - PPO
date: 2026-09-21
publish: false
---
# 1. Introduction

PPO (Proximal Policy Optimization) est un algorithme d'apprentissage par renforcement (_Reinforcement Learning_) de la famille des méthodes **Policy Gradient**. Il est généralement utilisé avec une architecture **Actor-Critic**.

Introduit par OpenAI en 2017, PPO cherche à apprendre une politique qui maximise les récompenses cumulées tout en évitant des mises à jour trop importantes de cette politique.

PPO est notamment apprécié pour sa relative simplicité d'utilisation, sa stabilité pratique et sa polyvalence. Il peut être utilisé dans des environnements à actions discrètes ou continues.

## Pourquoi PPO ?

Dans une méthode de gradient de politique, on ajuste les paramètres de la politique pour augmenter la probabilité des actions qui semblent bénéfiques.

Cependant, une mise à jour trop importante peut dégrader brutalement les performances de l'agent. PPO limite cet effet grâce à une fonction objectif dite **clipped surrogate objective**.

---

# 2. Rappels : formulation du problème

Un environnement de Reinforcement Learning contient notamment :

- Un **agent**, qui prend des décisions.
- Un **environnement**, avec lequel l'agent interagit.
- Un **état** $s_t$, observé à l'instant $t$.
- Une **action** $a_t$, choisie par l'agent.
- Une **récompense** $r_t$, renvoyée par l'environnement.
- Une **politique** $\pi_\theta$, qui détermine comment l'agent choisit ses actions.

L'objectif général est de trouver les paramètres $\theta$ qui maximisent le retour espéré :

$$ J(\theta) = \mathbb{E}_{\tau \sim \pi_\theta}\left[\sum_{t=0}^{T}\gamma^t r_t\right] $$

Où :

- $\theta$ représente les paramètres de la politique.
- $\tau$ représente une trajectoire d'interactions.
- $\gamma$ est le facteur d'actualisation, compris entre 0 et 1.
- $r_t$ est la récompense reçue à l'instant $t$.
- $T$ représente l'horizon de l'épisode.

Le facteur d'actualisation permet de donner généralement plus de poids aux récompenses proches qu'aux récompenses lointaines.

---

# 3. L'architecture Actor-Critic

PPO est couramment implémenté avec une architecture **Actor-Critic**, composée de deux fonctions qui jouent des rôles complémentaires.

## 3.1. Actor : apprendre la politique

L'Actor représente la politique :

$$ \pi_\theta(a \mid s) $$

Il reçoit un état et produit une distribution de probabilité sur les actions possibles. Une action est ensuite échantillonnée à partir de cette distribution.

Dans CarRacing, l'Actor peut par exemple produire des distributions pour :

- La direction (_steering_).
- L'accélération (_gas_).
- Le freinage (_brake_).

Pour des actions continues, la politique peut notamment être représentée par une distribution gaussienne paramétrée par le réseau.

## 3.2. Critic : évaluer les états

Le Critic estime la fonction de valeur d'état :

$$ V_\phi(s) $$

Cette fonction estime le retour futur attendu à partir d'un état, en suivant la politique considérée.

Le Critic aide à évaluer si les résultats observés sont meilleurs ou moins bons que prévu. Cette information sert notamment à calculer l'**Advantage**.

|Composant|Rôle|Sortie|
|---|---|---|
|Actor|Apprendre la politique et choisir les actions|Distribution de probabilité sur les actions|
|Critic|Estimer la valeur des états|Valeur $V(s)$|

L'Actor et le Critic peuvent partager une partie de leur réseau neuronal ou utiliser des réseaux séparés, selon l'implémentation.

---

# 4. Fonctionnement général de PPO

PPO suit un cycle d'apprentissage :

1. **Collecte des expériences**
    - L'agent interagit avec l'environnement en utilisant sa politique actuelle.
    - Il enregistre les états, actions, récompenses, états suivants et probabilités des actions.
2. **Calcul des retours et des avantages**
    - Le Critic estime les valeurs des états.
    - PPO calcule les retours cibles et les estimations d'Advantage, souvent avec GAE.
3. **Optimisation de la politique**
    - PPO compare la nouvelle politique à celle qui a servi à collecter les données.
    - Il optimise la fonction objectif _clipped_ sur plusieurs mini-batchs et plusieurs epochs.
4. **Nouvelle collecte**
    - Les données utilisées sont remplacées par une nouvelle collecte réalisée avec la politique mise à jour.

PPO est une méthode **On-policy** : les expériences utilisées pour une mise à jour sont collectées avec la politique courante (ou l'ancienne politique de cette itération). Elles peuvent être réutilisées pendant plusieurs epochs, mais ne constituent pas un grand historique réutilisé indéfiniment comme dans les méthodes **Off-policy** telles que DQN ou SAC.

---

# 5. Le ratio de probabilités

Le mécanisme central de PPO compare la probabilité d'une action sous la nouvelle politique à sa probabilité sous l'ancienne politique :

$$ r_t(\theta) = \frac{\pi_\theta(a_t \mid s_t)}{\pi_{\theta_{\mathrm{old}}}(a_t \mid s_t)} $$

Où :

- $\pi_\theta$ est la nouvelle politique.
- $\pi_{\theta_{\mathrm{old}}}$ est la politique qui a servi à collecter les expériences.
- $r_t(\theta)$ est le ratio de probabilités.

Interprétation :

|Ratio|Signification|
|---|---|
|$r = 1$|La probabilité de l'action n'a pas changé|
|$r > 1$|L'action est devenue plus probable|
|$r < 1$|L'action est devenue moins probable|

## Exemple

Supposons que l'ancienne politique attribue une probabilité de 0,2 à une action et que la nouvelle lui attribue une probabilité de 0,3.

$$ r_t(\theta) = \frac{0{,}3}{0{,}2} = 1{,}5 $$

La nouvelle politique rend cette action 1,5 fois plus probable, soit une augmentation relative de 50 %.

Le ratio ne dit pas, à lui seul, si cette évolution est souhaitable. Il faut également connaître l'Advantage de l'action.

---

# 6. L'Advantage Function

L'Advantage mesure si une action a été meilleure ou moins bonne que ce que le Critic prévoyait en moyenne pour l'état considéré.

$$ A^\pi(s_t, a_t) = Q^\pi(s_t, a_t) - V^\pi(s_t) $$

Où :

- $Q^\pi(s, a)$ estime le retour attendu après avoir choisi l'action $a$ dans l'état $s$.
- $V^\pi(s)$ estime le retour attendu à partir de l'état $s$ en suivant la politique.

Interprétation :

- $A > 0$ : l'action a été meilleure que prévu.
- $A < 0$ : l'action a été moins bonne que prévu.
- $A \approx 0$ : l'action a produit un résultat proche de la valeur attendue.

L'Advantage fournit donc un signal à l'Actor :

- Si l'Advantage est positif, on cherche généralement à augmenter la probabilité de l'action.
- Si l'Advantage est négatif, on cherche généralement à diminuer sa probabilité.

---

# 7. Le Clipped Surrogate Objective

C'est le mécanisme le plus caractéristique de PPO.

L'objectif est d'améliorer la politique sans encourager des changements excessifs de ses probabilités d'action.

La fonction objectif _clipped_ est :

$$ L^{CLIP}(\theta) = \mathbb{E}_t\left[ \min\left( r_t(\theta)A_t,; \operatorname{clip}\left(r_t(\theta), 1-\epsilon, 1+\epsilon\right)A_t \right) \right] $$

Où :

- $r_t(\theta)$ est le ratio de probabilités.
- $A_t$ est l'Advantage estimé.
- $\epsilon$ est le paramètre de clipping.
- $\operatorname{clip}(x, a, b)$ limite $x$ à l'intervalle $[a, b]$.

Une valeur courante de départ pour $\epsilon$ est $0{,}2$. Dans ce cas, le ratio est limité à l'intervalle :

$$ [1-\epsilon,, 1+\epsilon] = [0{,}8;\ 1{,}2] $$

## Exemple intuitif

Supposons :

- Ancienne probabilité : $0{,}2$.
- Nouvelle probabilité : $0{,}5$.
- Advantage : $A = 2$.
- Paramètre : $\epsilon = 0{,}2$.

Le ratio vaut :

$$ r = \frac{0{,}5}{0{,}2} = 2{,}5 $$

La première branche de l'objectif vaut :

$$ rA = 2{,}5 \times 2 = 5 $$

La branche avec clipping vaut :

$$ \operatorname{clip}(2{,}5;\ 0{,}8;\ 1{,}2) \times 2 = 1{,}2 \times 2 = 2{,}4 $$

L'objectif prend le minimum :

$$ \min(5;\ 2{,}4) = 2{,}4 $$

Le clipping limite ainsi l'intérêt, dans l'objectif, d'une augmentation trop importante de la probabilité d'une action avantageuse.

> **Attention :** le clipping ne bloque pas directement toutes les mises à jour des paramètres du réseau et ne garantit pas à lui seul une distance maximale entre les deux politiques. Il limite la contribution de certains changements de probabilités dans l'objectif d'optimisation.

---

# 8. Generalized Advantage Estimation (GAE)

PPO utilise souvent **GAE (Generalized Advantage Estimation)** pour estimer l'Advantage.

On commence par calculer l'erreur de différence temporelle (_Temporal Difference Error_) :

$$ \delta_t = r_t + \gamma V_\phi(s_{t+1}) - V_\phi(s_t) $$

Pour un état terminal, la valeur de l'état suivant est généralement considérée comme nulle. En pratique, les implémentations doivent également gérer correctement les fins de trajectoire et les troncatures.

L'estimation GAE est ensuite :

$$ \hat{A}_t^{GAE(\gamma,\lambda)} = \sum_{l=0}^{\infty} (\gamma\lambda)^l , \delta_{t+l} $$

Où :

- $\gamma$ est le facteur d'actualisation.
- $\lambda$ est le paramètre GAE.
- $\delta_t$ est l'erreur temporelle.

## Rôle de λ

- $\lambda = 0$ : GAE se réduit à l'erreur TD à une étape.
- $\lambda$ proche de 1 : davantage d'erreurs temporelles futures contribuent à l'estimation.

GAE permet de contrôler le compromis entre biais et variance :

- Des estimations à peu d'étapes ont souvent une variance plus faible, mais peuvent être plus biaisées.
- Des estimations utilisant davantage de récompenses futures peuvent réduire certains biais, mais augmenter la variance.

Une valeur fréquemment utilisée est `gae_lambda = 0,95`.

---

# 9. Les fonctions de perte de PPO

Dans une implémentation classique, l'apprentissage combine plusieurs termes.

## 9.1. Objectif de l'Actor

L'Actor optimise l'objectif _clipped_ :

$$ L^{CLIP}(\theta) $$

Il cherche à augmenter la probabilité des actions avantageuses et à réduire celle des actions désavantageuses, tout en limitant les changements excessifs.

## 9.2. Perte du Critic

Le Critic apprend à estimer les valeurs des états :

$$ L^{VF}(\phi) = \mathbb{E}_t\left[\left(V_\phi(s_t) - V_t^{target}\right)^2\right] $$

$V^{target}$ représente une cible de valeur, souvent construite à partir de l'Advantage estimé et de la valeur de l'état.

## 9.3. Bonus d'entropie

L'entropie mesure le degré d'incertitude ou de dispersion de la politique.

Pour une distribution discrète :

$$ H(\pi_\theta(\cdot \mid s)) = -\sum_a \pi_\theta(a \mid s)\log \pi_\theta(a \mid s) $$

Un bonus d'entropie peut encourager l'exploration en évitant que la politique devienne trop rapidement déterministe.

## 9.4. Objectif global

Avec une convention de maximisation, on peut écrire :

$$ L^{TOTAL} = L^{CLIP} - c_1 L^{VF} + c_2 H(\pi_\theta) $$

Où :

- $L^{CLIP}$ est l'objectif de l'Actor.
- $L^{VF}$ est la perte du Critic.
- $H$ est l'entropie de la politique.
- $c_1$ et $c_2$ pondèrent les différents termes.

> **Convention importante :** de nombreuses bibliothèques minimisent une fonction de perte. Elles utilisent donc des signes inversés par rapport à cette écriture de maximisation.

---

# 10. Pseudocode de PPO

```text
Initialiser les paramètres de l'Actor et du Critic

Pour chaque itération :

    1. Collecter des expériences avec la politique courante

       Pour chaque étape :
           Observer l'état s
           Choisir une action a avec l'Actor
           Exécuter l'action dans l'environnement
           Récupérer la récompense r et l'état suivant
           Stocker l'expérience et la probabilité de l'action

    2. Calculer les valeurs des états avec le Critic

    3. Calculer les retours et les avantages avec GAE

    4. Pour plusieurs epochs :

       Mélanger les expériences et les diviser en mini-batchs

       Pour chaque mini-batch :
           Calculer le ratio de probabilités
           Calculer l'objectif clipped de l'Actor
           Calculer la perte du Critic
           Calculer le bonus d'entropie
           Mettre à jour les paramètres de l'Actor et du Critic

    5. Collecter de nouvelles expériences avec la politique mise à jour
```

---

# 11. PPO appliqué à CarRacing-v3

CarRacing-v3, dans Gymnasium, est un environnement de conduite dans lequel l'agent doit parcourir un circuit.

## 11.1. Espace d'observation

Par défaut, l'observation est une image RGB :

$$ \text{Box}(0,\ 255,\ (96, 96, 3),\ \text{uint8}) $$

Elle représente l'environnement vu du dessus.

L'agent doit apprendre à extraire les informations utiles de cette image : position de la voiture, tracé de la piste, orientation et éléments de l'environnement.

## 11.2. Espace d'action

L'espace d'action est continu et comporte trois dimensions :

$$ a_t = [\text{steering},\ \text{gas},\ \text{brake}] $$

|Action|Intervalle|Signification|
|---|---|---|
|Steering|[-1, 1]|Direction gauche/droite|
|Gas|[0, 1]|Accélération|
|Brake|[0, 1]|Freinage|

La politique doit donc produire des actions continues. Une implémentation PPO adaptée peut modéliser ces actions à l'aide d'une distribution continue, par exemple une distribution gaussienne.

## 11.3. Architecture possible

Une architecture possible pour les observations sous forme d'images est :

1. **CNN (Convolutional Neural Network)**
    - Extrait des caractéristiques visuelles de l'image.
2. **Actor**
    - Produit les paramètres de la distribution des actions continues.
3. **Critic**
    - Estime la valeur de l'état observé.

Pour un premier exercice, il est possible d'utiliser une implémentation PPO existante, puis de reconstruire progressivement les composants afin de comprendre leur fonctionnement.

---

# 12. Hyperparamètres importants

Les valeurs ci-dessous sont des points de départ courants, pas des paramètres garantis optimaux pour CarRacing-v3.

|Hyperparamètre|Rôle|Valeur indicative|
|---|---|---|
|`learning_rate`|Taux d'apprentissage|0.0003|
|`gamma`|Facteur d'actualisation|0.99|
|`gae_lambda`|Paramètre GAE|0.95|
|`clip_range`|Limite de clipping|0.2|
|`n_steps`|Nombre d'étapes collectées par environnement avant une mise à jour|2048|
|`batch_size`|Taille des mini-batchs|64|
|`n_epochs`|Nombre de passes d'optimisation|10|
|`ent_coef`|Coefficient du bonus d'entropie|0.0 à 0.01|

Les bons réglages dépendent notamment de l'architecture du réseau, du prétraitement des observations, du nombre d'environnements parallèles et du budget d'entraînement.

---

# 13. Avantages et limites de PPO

## Avantages

- Algorithme relativement simple à mettre en œuvre.
- Fonctionne avec des actions discrètes et continues.
- Combine collecte d'expériences et plusieurs passes d'optimisation.
- Le clipping contribue à rendre les mises à jour plus prudentes.
- Large utilisation dans les environnements simulés et les tâches de contrôle.

## Limites

- Méthode On-policy : les données deviennent rapidement moins adaptées lorsque la politique change.
- Peut nécessiter beaucoup d'interactions avec l'environnement.
- Les performances dépendent des hyperparamètres et du prétraitement.
- Le clipping ne garantit pas à lui seul la stabilité ou la convergence.
- L'apprentissage à partir d'images peut être coûteux en calcul.

---

# 14. Comparaison avec d'autres algorithmes

|Algorithme|Famille|Type|Caractéristique|
|---|---|---|---|
|REINFORCE|Policy Gradient|On-policy|Optimise directement la politique, sans Critic obligatoire|
|A2C|Actor-Critic|On-policy|Utilise un Critic pour estimer l'Advantage|
|PPO|Actor-Critic / Policy Gradient|On-policy|Utilise un objectif _clipped_|
|DQN|Value-based|Off-policy|Apprend une fonction Q pour des actions discrètes|
|DDPG|Actor-Critic|Off-policy|Contrôle continu déterministe|
|TD3|Actor-Critic|Off-policy|Variante améliorée de DDPG|
|SAC|Actor-Critic|Off-policy|Contrôle continu avec objectif de maximum d'entropie|

---

# 15. Ce qu'il faut retenir

PPO en quelques points :

- **Famille :** Policy Gradient.
- **Architecture courante :** Actor-Critic.
- **Type :** On-policy.
- **Politique :** généralement stochastique.
- **Mécanisme central :** Clipped Surrogate Objective.
- **Estimation de l'Advantage :** souvent GAE.
- **Objectif :** améliorer la politique sans encourager des changements trop importants à chaque mise à jour.
- **Applications :** robotique, contrôle continu, environnements simulés et jeux.

## Les trois mécanismes à maîtriser en priorité

1. **Le ratio** $r_t(\theta)$ : compare les probabilités d'une action entre l'ancienne et la nouvelle politique.
2. **Le Clipped Surrogate Objective** : limite l'incitation à effectuer des changements trop importants.
3. **Le GAE** : fournit une estimation de l'Advantage en contrôlant le compromis biais-variance.

---







# Sources

[OpenAI paper, Proximal Policy Optimization Algorithms](https://arxiv.org/pdf/1707.06347)
[ICLR détails d'implémentation](https://iclr-blog-track.github.io/2022/03/25/ppo-implementation-details/)