Ce projet est un LGP en rust dont chaque programme tient dans un u64.

Format du génome : 
  - 8 lignes de 8 bits, afin d'utiliser les 64 bits au total et de ne pas perdre de bit non utilisés
  - Sur chaque ligne l'ordre des bits : destination (0 à 1), registre (2 à 3), input (4 à 5) et opérande (6 à 7)
    Ce qui donne la forme suivante : R[dest] = R[reg] op I[input]
  - Les 4 registres sont initialisés à 0
  - Les 4 input sont : x, x_dot, theta, theta_dot
  - Les 4 opérandes sont : + - * /
  - La sortie est R0 et l'action est droite si positive et gauche sinon
  - La division par 0 et les résultats non définis donnent 0

Pour l'évaluation on fait la moyenne sur sur plusieurs épisodes, ensuite on fait une sélection en commençant par trier les résultats par ordre décroissant.
Puis intervient la mutation avec une inversion de certains bits aléatoirement

Pour lancer le code il faut faire dans le terminal : cargo build, cargo run

En résultat on obtient le score de chaque génération, à quelle génération l'objectif est atteint ainsi que le programme gagnant
