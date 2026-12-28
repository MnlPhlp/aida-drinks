# Local development with hot reload
serve:
    dx serve --web

test:
    cargo test

# Finished site in dist/public, as deployed to https://<user>.github.io/<base>/
build base="aida-drinks":
    scripts/build.sh {{base}}
