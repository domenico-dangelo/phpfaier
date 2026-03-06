FROM php:8.2-alpine

LABEL maintainer="Domenico D'Angelo <domenicodangelo1@gmail.com>"

WORKDIR /var/www
RUN apk add --no-cache \
    curl \
    gcc \
    && curl -sS https://getcomposer.org/installer | php -- --install-dir=/usr/bin --filename=composer \
    && curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- --default-toolchain stable -y
RUN apk add --no-cache musl-dev
RUN composer require --dev "squizlabs/php_codesniffer=*"

ENV PATH="/root/.cargo/bin:${PATH}"

CMD ["sh"]