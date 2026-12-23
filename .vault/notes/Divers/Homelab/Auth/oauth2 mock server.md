---
title: axa oauth2 mock server
tags:
  - auth
  - jwt
  - oauth2
date: 2026-12-23
publish: true
---
# Principe

Docker qui démarre un serveur oauth2 léger pour dev en local et facilement tester.
Pas de swagger mais page de debug http://localhost:8080/default/debugger

endpoint de config :  http://localhost:8080/default/.well-known/openid-configuration
# Exemple de fichier de config 

```json
{
  "interactiveLogin": true,
  "tokenCallbacks": [
    {
      "issuerId": "default",
      "tokenExpiry": 3600,
      "requestMappings": [
        {
          "requestParam": "grant_type",
          "match": "authorization_code",
          "claims": {
            "aud": ["mon-api"],
            "realm_access": { "roles": ["user"] }
          }
        },
        {
          "requestParam": "grant_type",
          "match": "client_credentials",
          "claims": {
            "sub": "service",
            "aud": ["mon-api"],
            "realm_access": { "roles": ["admin"] }
          }
        }
      ]
    }
  ]
}
```

# Compose

```yaml
services:
  mock-oauth:
    image: ghcr.io/navikt/mock-oauth2-server:6.0.4
    ports:
      - "8080:8080"
    environment:
      JSON_CONFIG_PATH: /config/mock-oauth.json
    volumes:
      - ./mock-oauth.json:/config/mock-oauth.json:ro
```


# Source 

[Github](https://github.com/navikt/mock-oauth2-server)