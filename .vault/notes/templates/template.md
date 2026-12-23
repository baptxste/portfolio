<%*
let titre = tp.file.title;
if (titre.startsWith("Untitled") || titre.startsWith("Sans titre")) {
  titre = await tp.system.prompt("Titre de la note") || titre;
  await tp.file.rename(titre);
}
-%>
---
title: "<% titre %>"
tags:
  - demo
  - latex
  - formatage
date: <% tp.date.now("YYYY-MM-DD") %>
publish: false
---