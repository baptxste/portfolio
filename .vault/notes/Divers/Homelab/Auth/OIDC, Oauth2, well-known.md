---
title: OIDC, Oauth2, well-known
tags:
  - oidc
  - auth
  - oauth2
date: 2026-12-23
publish: true
---
# OAuth 2.0, OIDC et well-known


- **OAuth 2.0** : autorisation (« cette app a le droit d'appeler cette API »).
- **OIDC** : couche au-dessus d'OAuth 2.0 pour l'authentification (« voici qui est l'utilisateur »).
- **Well-known** : annuaire des adresses du serveur d'authentification.

## Hiérarchie et équivalents

```
HTTP + TLS
└── OAuth 2.0 (autorisation)
    ├── PKCE, JWT access token (RFC 9068), découverte (RFC 8414)
    └── OpenID Connect (authentification)
        └── ID token (JWT), userinfo, openid-configuration
```

| Protocole | Rôle                    | Remarque                                                                  |
| --------- | ----------------------- | ------------------------------------------------------------------------- |
| OAuth 2.0 | Autorisation            | Base d'OIDC                                                               |
| OIDC      | Authentification        | Courant pour le web et le mobile                                          |
| SAML 2.0  | Authentification et SSO | Équivalent XML, surtout en entreprise                                     |
| CAS       | SSO web                 | Surtout dans les universités                                              |

## Les tokens

|Token|Destinataire|Usage|
|---|---|---|
|Access token|API|Autoriser les requêtes|
|ID token (OIDC)|App|Savoir qui est connecté|
|Refresh token|Serveur d'auth|Obtenir de nouveaux tokens|

> Ne pas envoyer l'ID token à l'API.

`client_credentials` : flux de machine à machine, sans utilisateur (OAuth 2.0 seul).

## Well-known

- OIDC : `{issuer}/.well-known/openid-configuration`
- OAuth 2.0 (RFC 8414) : `/.well-known/oauth-authorization-server`. La RFC l'insère entre l'hôte et le chemin de l'issuer ; certains serveurs, dont le mock, le placent aussi après.

Champs utiles : `issuer`, `authorization_endpoint`, `token_endpoint`, `jwks_uri`, `end_session_endpoint`.

**Intérêt** : on configure seulement l'issuer, les adresses sont découvertes.

### Exemple : mock (extrait, illustratif)

`GET http://localhost:8080/default/.well-known/openid-configuration`

```json
{
  "issuer": "http://localhost:8080/default",
  "authorization_endpoint": "http://localhost:8080/default/authorize",
  "token_endpoint": "http://localhost:8080/default/token",
  "userinfo_endpoint": "http://localhost:8080/default/userinfo",
  "end_session_endpoint": "http://localhost:8080/default/endsession",
  "jwks_uri": "http://localhost:8080/default/jwks",
  "response_types_supported": ["code", "none", "id_token", "token"],
  "subject_types_supported": ["public"],
  "id_token_signing_alg_values_supported": ["RS256"]
}
```

### Exemple : Keycloak (extrait, illustratif)

`GET https://auth.exemple.fr/realms/mon-realm/.well-known/openid-configuration`

```json
{
  "issuer": "https://auth.exemple.fr/realms/mon-realm",
  "authorization_endpoint": "https://auth.exemple.fr/realms/mon-realm/protocol/openid-connect/auth",
  "token_endpoint": "https://auth.exemple.fr/realms/mon-realm/protocol/openid-connect/token",
  "userinfo_endpoint": "https://auth.exemple.fr/realms/mon-realm/protocol/openid-connect/userinfo",
  "end_session_endpoint": "https://auth.exemple.fr/realms/mon-realm/protocol/openid-connect/logout",
  "jwks_uri": "https://auth.exemple.fr/realms/mon-realm/protocol/openid-connect/certs",
  "grant_types_supported": ["authorization_code", "client_credentials", "refresh_token"],
  "scopes_supported": ["openid", "profile", "email", "offline_access"],
  "code_challenge_methods_supported": ["plain", "S256"]
}
```

## Passer du mock à Keycloak

```
# dev
OIDC_ISSUER=http://localhost:8080/default

# prod
OIDC_ISSUER=https://auth.exemple.fr/realms/mon-realm
```

Le well-known n'aligne que les adresses. À vérifier à la main :

- [ ] `client_id` identique ou configurable
- [ ] `redirect_uri` de l'app déclarée dans Keycloak
- [ ] `aud` attendue par l'API (mapper « audience »)
- [ ] Rôles au même endroit (`realm_access.roles`)
- [ ] Scopes autorisés (ex. `offline_access`)
- [ ] HTTPS en production

## Pièges en local

- Sur un iPhone, `localhost` désigne le téléphone.
- L'app et l'API doivent utiliser le même issuer.
- Le mock est permissif : tester aussi contre un vrai Keycloak.
- Tester les refus : token expiré, mauvaise audience, rôle manquant.