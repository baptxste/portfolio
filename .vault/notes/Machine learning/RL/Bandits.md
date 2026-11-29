---
title: Bandits
tags:
  - bandit
  - RL
  - e-greedy
  - UCB
  - thomson
  - todo
date: 2026-11-29
publish: true
---
# Bandits

Sert partout où il y a besoin de choisir entre plusieurs options en apprenant au fur et à mesure, sans avoir besoin de planifier sur le long terme.

Cas d'application :
- Recommandation publicitaire (le clic est la récompense).
- Essais cliniques : on alloue plus de patients au traitement qui semble le plus efficace.
- Tarification dynamique : on teste plusieurs prix et on converge vers le plus rentable.

## Principe

Dans un bandit, l'agent a le choix entre plusieurs bras. Chaque bras a une distribution de récompense (par exemple une probabilité de succès), mais ces distributions sont inconnues de l'agent au départ. On note $q^*(a)$ l'espérance réelle de la récompense du bras $a$.

Le but est d'allier **exploration** (tester des bras pour mieux les connaître) et **exploitation** (jouer le bras qui semble le meilleur) : cf. les algorithmes suivants.

À chaque tour :

1. L'agent choisit un bras $a$.
2. Il reçoit une récompense $r$ tirée dans la distribution de ce bras.
3. Il met à jour son estimation de la valeur de ce bras.

Dans un bandit, l'environnement est **sans état** : chaque tour est indépendant, et l'action n'influence que la récompense immédiate, jamais la situation suivante. Il n'y a pas de notion d'observation avant de prendre une décision (sauf dans le cas du bandit contextuel). En revanche, l'agent observe la récompense du bras joué, et uniquement celle-là : il ne voit pas ce qu'aurait donné un autre bras (_bandit feedback_).

## Estimation de la valeur d'un bras

$$ Q(a) \leftarrow Q(a) + \frac{1}{N(a)}\left(r - Q(a)\right) $$

où :

- $Q(a)$ est l'estimation de la valeur du bras $a$ : en gros, la récompense moyenne observée pour ce bras. Elle tend vers $q^*(a)$ quand $N(a)$ grandit.
- $N(a)$ est le nombre de fois où l'on a tiré le bras $a$.
- $r - Q(a)$ est l'erreur de prédiction : on corrige l'estimation dans la direction de ce qu'on vient d'observer.

Cette formule donne la moyenne des récompenses sans avoir à stocker tout l'historique.

## Regret

On mesure la qualité d'un algorithme par son **regret** : la récompense perdue par rapport à un agent qui aurait joué le meilleur bras dès le départ.

$$ \text{Regret}(T) = T \cdot \max_a q^*(a) - \sum_{t=1}^{T} r_t $$

Un bon algorithme a un regret qui croît lentement (idéalement de façon logarithmique en $T$).

## $\epsilon$-greedy

On tire le meilleur bras (celui avec le $Q(a)$ le plus élevé) avec une probabilité $1-\epsilon$, et dans l'autre cas ($\epsilon$) on tire un bras au hasard.

- Avantage : très simple à implémenter.
- Limite : l'exploration est aveugle (un bras clairement mauvais est retesté autant qu'un bras prometteur) et elle ne diminue pas avec le temps, sauf si on fait décroître $\epsilon$.

## UCB - Upper Confidence Bound

$$ a_t = \arg\max_a \left[ Q(a) + c\sqrt{\frac{\ln t}{N(a)}} \right] $$

- $t$ est le nombre de tours.
- $c$ est le facteur d'exploration : plus il est grand, plus l'agent explore.
- $Q(a)$ est le terme d'exploitation, et $c\sqrt{\frac{\ln t}{N(a)}}$ est le bonus d'incertitude (terme d'exploration).

L'idée est l'optimisme face à l'incertitude : on joue le bras dont la valeur **plausible maximale** est la plus haute.
- Plus un bras est joué ($N(a)$ grand), plus son bonus diminue : on est de plus en plus sûr de sa valeur.
- Plus le temps passe sans qu'on joue un bras, plus son bonus augmente (via $\ln t$), donc il finit par être rejoué.
- Un bras jamais joué ($N(a) = 0$) a un bonus infini : chaque bras est donc essayé au moins une fois.

Contrairement à $\epsilon$-greedy, l'exploration est dirigée vers les bras incertains et diminue naturellement avec le temps. Le regret est logarithmique.

## Thompson Sampling

Approche bayésienne : on ne garde pas uniquement une estimation $Q(a)$ par bras, mais une **distribution de probabilité** sur sa valeur.

À chaque tour :

1. On tire un échantillon dans la distribution de chaque bras.
2. On joue le bras dont l'échantillon est le plus élevé.
3. On observe la récompense et on met à jour la distribution du bras joué.

Un bras peu testé a une distribution large, donc il peut être choisi par chance (exploration). Un bras très testé a une distribution étroite autour de sa vraie valeur (exploitation).

On choisit le type de distribution en fonction de la tâche :

|Type de récompense|Distribution de la récompense|Distribution sur le paramètre (a priori)|
|---|---|---|
|Binaire (clic / pas clic)|Bernoulli|Beta|
|Comptage (nombre d'achats)|Poisson|Gamma|
|Réelle continue|Gaussienne|Gaussienne (ou Normale-Gamma si la variance est inconnue)|
|Plusieurs catégories|Catégorielle|Dirichlet|

On choisit de préférence une distribution **conjuguée** : la mise à jour bayésienne a alors une forme simple.

Exemple Bernoulli / Beta : chaque bras a une distribution Beta$(\alpha_a, \beta_a)$, initialisée à Beta$(1, 1)$ (uniforme, on ne sait rien). Après un succès, $\alpha_a \leftarrow \alpha_a + 1$ ; après un échec, $\beta_a \leftarrow \beta_a + 1$.

## Comparaison

|Algorithme|Exploration|Déterministe ?|Remarque|
|---|---|---|---|
|$\epsilon$-greedy|Aléatoire, fixe|Non|Simple mais peu efficace|
|UCB|Dirigée par un bonus d'incertitude|Oui|Regret logarithmique, paramètre $c$ à régler|
|Thompson Sampling|Dirigée par l'incertitude (échantillonnage)|Non|Souvent le meilleur en pratique, flexible|

# Bandit Contextuel

Variante du bandit où l'agent **observe un contexte $x_t$ avant de choisir** son action (par exemple le profil de l'utilisateur, l'heure, l'appareil utilisé). La meilleure action dépend donc du contexte : la récompense attendue est $q^*(x, a)$.

À chaque tour :

1. L'agent observe un contexte $x_t$.
2. Il choisit un bras $a_t$ en fonction de $x_t$.
3. Il reçoit la récompense $r_t$ du bras joué uniquement.
4. Il met à jour son modèle.

Le contexte est une sorte d'état, mais **l'action ne l'influence pas** : le contexte suivant est tiré indépendamment. C'est ce qui le distingue du RL complet.

||Avant l'action|Après l'action|L'action influence le futur ?|
|---|---|---|---|
|Bandit classique|rien|récompense du bras joué|Non|
|Bandit contextuel|contexte $x$|récompense du bras joué|Non|
|RL complet (MDP)|état $s$|récompense + nouvel état $s'$|Oui|

On cherche à apprendre une politique $\pi(a \mid x)$ qui choisit la meilleure action pour chaque contexte.

## Cas d'application

- Recommandation personnalisée (articles, vidéos, produits) : le contexte est le profil de l'utilisateur.
- Publicité ciblée : choisir la pub en fonction de l'utilisateur et de la page.
- Santé : choisir un traitement en fonction des caractéristiques du patient.

## Algorithmes

L'idée générale est de modéliser la récompense attendue comme une fonction du contexte, puis d'appliquer les mêmes principes d'exploration que dans le bandit classique.

### LinUCB

On suppose que la récompense attendue est linéaire en le contexte, avec un vecteur de paramètres $\theta_a$ par bras :

$$ \mathbb{E}[r \mid x, a] = x^\top \theta_a $$

Pour chaque bras, on maintient :

$$ A_a = I + \sum_{t} x_t x_t^\top, \qquad b_a = \sum_{t} r_t x_t, \qquad \hat{\theta}_a = A_a^{-1} b_a $$

où les sommes portent sur les tours où le bras $a$ a été joué. On joue ensuite :

$$ a_t = \arg\max_a \left[ x_t^\top \hat{\theta}_a + \alpha \sqrt{x_t^\top A_a^{-1} x_t} \right] $$

- $x_t^\top \hat{\theta}_a$ est la récompense prédite (exploitation).
- $\alpha\sqrt{x_t^\top A_a^{-1} x_t}$ est le bonus d'incertitude : il est grand si le contexte $x_t$ ressemble peu à ceux déjà vus pour ce bras (exploration). C'est l'équivalent de UCB.
- $\alpha$ règle l'intensité de l'exploration, comme $c$ dans UCB.

### Thompson Sampling contextuel

On garde une distribution (par exemple gaussienne) sur les paramètres $\theta_a$ de chaque bras, on tire un $\tilde{\theta}_a$ dans chacune, puis on joue le bras qui maximise $x_t^\top \tilde{\theta}_a$.

### $\epsilon$-greedy contextuel

On entraîne un modèle de prédiction de la récompense (régression, réseau de neurones) et on joue l'action prédite comme la meilleure avec probabilité $1-\epsilon$, une action aléatoire sinon.