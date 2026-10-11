# syntax=docker/dockerfile:1.7
# Pattern CAD web UI image (P1-054/P1-055): static build served by nginx,
# which also proxies /v1 and /health to the API. Non-root nginx.

FROM node:24.18.0-slim AS build
RUN corepack enable && corepack prepare pnpm@11.21.0 --activate
WORKDIR /src
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml tsconfig.base.json ./
COPY apps/web apps/web
COPY apps/desktop/package.json apps/desktop/package.json
COPY packages packages
COPY fixtures fixtures
RUN pnpm install --frozen-lockfile && pnpm --filter @pattern-cad/web build

FROM nginx:1.27.5-alpine AS web
COPY deploy/docker/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=build /src/apps/web/dist /usr/share/nginx/html
RUN chown -R nginx:nginx /var/cache/nginx /var/run /usr/share/nginx/html \
 && sed -i 's/^user /# user /' /etc/nginx/nginx.conf \
 && sed -i 's#pid .*#pid /tmp/nginx.pid;#' /etc/nginx/nginx.conf
USER nginx
EXPOSE 8080
HEALTHCHECK --interval=10s --timeout=3s --retries=6 CMD wget -qO- http://127.0.0.1:8080/healthz >/dev/null || exit 1
