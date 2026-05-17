# tautulli2tracearr

Proxy compatible avec l'API [Tautulli](https://github.com/Tautulli/Tautulli) (v2) qui traduit les
appels vers l'API publique de [Tracearr](https://github.com/connorgallopo/Tracearr).

```
LunaSea / clients Tautulli  ─►  tautulli2tracearr  ─►  Tracearr
       /api/v2?apikey=…&cmd=…              /api/v1/public/…
```

## Configuration

Variables d'environnement :

| Variable | Requis | Défaut | Description |
| --- | --- | --- | --- |
| `TRACEARR_URL` | oui | — | Base URL de Tracearr (ex : `https://tracearr.example.com`). |
| `TRACEARR_TOKEN` | oui | — | Token public Tracearr (`trr_pub_…`). Settings → General → API tokens. |
| `TAUTULLI_API_KEY` | oui | — | Clé que les clients enverront via `?apikey=`. Choisis ce que tu veux. |
| `TRACEARR_SERVER_ID` | non | — | UUID du serveur Tracearr à interroger par défaut (utile en multi-serveur). |
| `BIND_ADDR` | non | `0.0.0.0:8181` | Adresse d'écoute. `8181` = port Tautulli par défaut. |
| `REQUEST_TIMEOUT_SECS` | non | `30` | Timeout des appels vers Tracearr. |
| `RUST_LOG` | non | `info,tautulli2tracearr=debug,tower_http=info` | Filtre `tracing-subscriber`. |

## Lancer

### En local (cargo)

```bash
TRACEARR_URL=https://tracearr.example.com \
TRACEARR_TOKEN=trr_pub_xxxxxxxx \
TAUTULLI_API_KEY=changeme \
cargo run --release
```

### En conteneur (image `scratch` ~5-6 Mo)

```bash
docker build -t tautulli2tracearr .
docker run --rm -p 8181:8181 \
  -e TRACEARR_URL=https://tracearr.example.com \
  -e TRACEARR_TOKEN=trr_pub_xxxxxxxx \
  -e TAUTULLI_API_KEY=changeme \
  tautulli2tracearr
```

### Via docker compose

```bash
cp .env.example .env
$EDITOR .env        # remplir TRACEARR_URL, TRACEARR_TOKEN, TAUTULLI_API_KEY
docker compose up -d
```

Le compose monte le conteneur en `read_only`, drop toutes les capabilities et active `no-new-privileges`.

Le binaire est lié statiquement à musl, et l'image finale est `FROM scratch` (rien d'autre que le binaire). Les certificats Mozilla sont embarqués dans le binaire via `rustls` + `webpki-roots`, donc TLS vers Tracearr fonctionne sans CA bundle externe. Le conteneur tourne en `USER 65534:65534` (nobody).

Dans LunaSea, ajoute un module Tautulli pointant sur l'URL du proxy avec `TAUTULLI_API_KEY` comme clé.

## Commandes Tautulli prises en charge

### Mappées vers Tracearr
| `cmd` Tautulli | Endpoint Tracearr |
| --- | --- |
| `status` | `GET /health` |
| `get_server_identity`, `get_server_info`, `get_server_pref`, `get_server_friendly_name` | `GET /health` |
| `get_activity` | `GET /streams` |
| `get_history` | `GET /history` |
| `get_users`, `get_users_table`, `get_user`, `get_user_names` | `GET /users` |
| `get_plays_by_date`, `get_plays_by_dayofweek`, `get_plays_by_hourofday`, `get_plays_by_top_10_platforms` | `GET /activity` |
| `terminate_session` | `POST /streams/{id}/terminate` |

### Réponses vides (Tracearr n'expose pas l'équivalent)
`get_recently_added`, `get_libraries`, `get_libraries_table`, `get_library`, `get_library_names`,
`get_metadata`, `get_children_metadata`, `get_home_stats`, `get_user_watch_time_stats`,
`get_library_watch_time_stats`, `get_user_player_stats`, `get_library_user_stats`,
`get_user_logins`, `get_user_ips`, `get_synced_items`, `get_geoip_lookup`, `search`,
`get_plays_per_month`, `get_plays_by_top_10_users`, `get_plays_by_stream_type`,
`get_plays_by_source_resolution`, `get_plays_by_stream_resolution`,
`get_stream_type_by_top_10_platforms`, `get_stream_type_by_top_10_users`.

Les clients reçoivent une réponse Tautulli valide avec `data` vide plutôt qu'une erreur, afin que LunaSea n'affiche pas d'écran d'erreur.

### No-ops admin
`backup_config`, `backup_db`, `delete_cache`, `delete_image_cache`, `delete_temp_sessions`, `delete_user` répondent `success` sans rien faire (le proxy ne touche pas à Tracearr).

## Architecture

```
src/
├── main.rs              — bootstrap tokio + axum
├── config.rs            — chargement env vars
├── error.rs             — type d'erreur, mappage vers enveloppe Tautulli
├── handlers/
│   ├── mod.rs           — routeur axum, state
│   └── api_v2.rs        — dispatcher sur ?cmd=
├── tracearr/
│   ├── client.rs        — client HTTP typé pour /api/v1/public/*
│   └── types.rs         — DTOs Tracearr (serde)
├── tautulli/
│   └── envelope.rs      — helpers d'enveloppe { response: {...} } + DataTables
└── mappers/             — un module par famille de réponse (streams, history, users, ...)
```

## Limitations connues

- `pms_image_proxy` n'est pas implémenté ; les vignettes Plex retournées par les sessions/historique sont des chemins relatifs côté Plex que Tracearr ne sert pas.
- Les `user_id` Tautulli sont des entiers ; Tracearr utilise des UUIDs. Le proxy hash l'UUID en `i64` stable ; un client qui requête par `user_id` ne pourra pas faire de round-trip.
- `get_metadata` retourne `{}` : aucun équivalent public côté Tracearr.
- Pas de cache : si le polling de `get_activity` (~5s côté LunaSea) charge trop Tracearr, ajouter un cache court (TTL 1-2s) dans `handlers/api_v2.rs`.
