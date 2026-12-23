# Moby Name Generator (Rust)

Petite application web qui génère des noms de style Docker/Moby (`adjectif-nom`),
avec le choix du sentiment de l'adjectif : **positif**, **neutre**, **négatif** ou aléatoire.

## Stack

- **Rust** + [axum](https://github.com/tokio-rs/axum) (serveur HTTP + API JSON)
- Frontend HTML/JS embarqué dans le binaire (`include_str!`)
- Déploiement via **Dockerfile** multi-stage + **docker-compose**

## Lancement

```bash
docker compose up -d --build
```

Puis ouvrir http://localhost:8080

## API

| Endpoint | Description |
|---|---|
| `GET /api/generate?sentiment=positive` | adjectif positif + nom |
| `GET /api/generate?sentiment=negative` | adjectif négatif + nom |
| `GET /api/generate?sentiment=neutral`  | adjectif neutre + nom |
| `GET /api/generate?sentiment=random` (ou sans paramètre) | sentiment tiré au sort |
| `GET /healthz` | sonde de santé Docker |

Exemple :

```json
{ "name": "loving-bohr", "adjective": "loving", "noun": "bohr", "sentiment": "positive" }
```

## Développement local (avec Cargo installé)

```bash
cargo run                # écoute sur 0.0.0.0:8080 (variable ADDR pour changer)
cargo test               # tests des listes et de la génération
```

## Cible ARM32 (ARMv7)

Pour une cible ARM32 :

```bash
docker compose -f docker-compose.arm32.yml up -d --build
```

Puis ouvrir http://localhost:8080

⚠️ Nécessite qemu-user-static (déjà inclus dans Docker Desktop) pour la cross-compilation amd64 → arm32.

## Notes réseau (environnement avec miroir de registry)

Si `docker compose up --build` échoue sur `failed to resolve source metadata`
(BuildKit ne passe pas par le miroir du démon), forcer le builder classique du démon :

```bash
set DOCKER_BUILDKIT=0
set COMPOSE_DOCKER_CLI_BUILD=0
docker compose up -d --build
```
