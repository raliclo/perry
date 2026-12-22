#!/bin/sh
# Regenerates trust-certs.pem (#17559): chains whose issuer or leaf OpenSSL
# refuses although every signature verifies, and valid chains beside them. Each
# certificate follows a line `== name`. Every leaf uses localhost-key.pem; the
# CA keys are throwaway and not kept. Run from this directory with OpenSSL 3.4
# or newer.
set -eu
here=$PWD
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
cp localhost-key.pem "$tmp/leaf.key"
cd "$tmp"
san="subjectAltName=DNS:localhost,IP:127.0.0.1"
ids="subjectKeyIdentifier=hash
authorityKeyIdentifier=keyid"
ca="basicConstraints=critical,CA:TRUE
$ids"
signs="keyUsage=critical,keyCertSign,cRLSign"
leaf="basicConstraints=critical,CA:FALSE
$ids"
expired="-not_before 20200101000000Z -not_after 20200201000000Z"
: > all
issue() { # name key subject issuer issuer-key extensions [validity]
  [ -f "$2.key" ] || openssl genpkey -algorithm EC \
    -pkeyopt ec_paramgen_curve:P-256 -out "$2.key"
  printf '%s\n' "$6" > ext
  openssl req -new -key "$2.key" -subj "$3" -out csr
  if [ "$4" = self ]; then
    signer="-key $2.key"
  else
    signer="-CA $4.pem -CAkey $5.key"
  fi
  # shellcheck disable=SC2086
  openssl x509 -req -in csr $signer -set_serial "0x$(openssl rand -hex 8)" \
    -extfile ext -out "$1.pem" ${7:--days 36500}
  { echo "== $1"; cat "$1.pem"; } >> all
}
root() { issue "$1" "$1" "/CN=Perry Test $1" self - "$2" "${3:-}"; }
under() { issue "$1" "$1" "/CN=Perry Test $1" "$2" "$2" "$3" "${4:-}"; }
leaf() { # name issuer extensions [subject [validity]]
  issue "$1" leaf "${4:-/CN=localhost}" "$2" "$2" "$3" "${5:-}"
}
plain="$san
$leaf"

root root "$ca
$signs"
under intermediate root "$ca
$signs"
leaf leaf root "$plain"
leaf leaf-by-intermediate intermediate "$plain"

# A root that may not issue the leaf.
root no-sign-root "$ca
keyUsage=critical,cRLSign"
root not-ca-root "$leaf"
root expired-root "$ca
$signs" "$expired"
root client-root "$ca
$signs
extendedKeyUsage=clientAuth"
root critical-root "$ca
$signs
1.2.3.4=critical,ASN1:UTF8String:x"
root path-root "basicConstraints=critical,CA:TRUE,pathlen:0
$signs
$ids"
under path-intermediate path-root "$ca
$signs"
# An intermediate that may not, under the good root.
under no-sign-intermediate root "$ca
keyUsage=critical,cRLSign"
under expired-intermediate root "$ca
$signs" "$expired"
for issuer in no-sign-root not-ca-root expired-root client-root critical-root \
  path-intermediate no-sign-intermediate expired-intermediate; do
  leaf "leaf-by-$issuer" "$issuer" "$plain"
done

# A leaf that may not serve TLS, or names another key as its issuer's.
leaf leaf-crl-usage root "$plain
keyUsage=critical,cRLSign"
issue twin root "/CN=Perry Test root" self - "basicConstraints=critical,CA:TRUE
subjectKeyIdentifier=01:02:03:04"
leaf ca-leaf root "$san
$ca"
issue self-signed leaf /CN=localhost self - "$san
$leaf"
issue self-signed-ca leaf /CN=localhost self - "$san
$ca"
issue self-signed-ca-usage leaf /CN=localhost self - "$san
$ca
$signs"
issue self-signed-ca-client leaf /CN=localhost self - "$san
$ca
extendedKeyUsage=clientAuth"

# A new root, also cross-signed by the good root and by the expired one.
root new-root "$ca
$signs"
issue cross new-root "/CN=Perry Test new-root" root root "$ca
$signs"
issue cross-by-expired new-root "/CN=Perry Test new-root" \
  expired-root expired-root "$ca
$signs"
leaf leaf-by-new-root new-root "$plain"

leaf wildcard root "subjectAltName=DNS:*.example.com
$leaf" /CN=x
leaf wildcard-tld root "subjectAltName=DNS:*.com
$leaf" /CN=x
leaf wildcard-tld-cn root "$leaf" "/CN=*.com"

# Names: a Common Name counts when no DNS name is present.
leaf cn-only root "$leaf"
leaf cn-other root "$leaf" /CN=other.example
leaf cn-wildcard root "$leaf" "/CN=*.example.com"
leaf cn-with-ip root "subjectAltName=IP:127.0.0.1
$leaf"
leaf cn-with-email root "subjectAltName=email:a@example.com
$leaf"
leaf ip-only root "subjectAltName=IP:127.0.0.1
$leaf" /O=Perry
leaf partial-wildcard root "subjectAltName=DNS:f*.example.com
$leaf" /CN=x

# Refused whatever the issuer, and a CA as the server's own certificate.
leaf client-leaf root "$plain
extendedKeyUsage=clientAuth"
leaf critical-leaf root "$plain
1.2.3.4=critical,ASN1:UTF8String:x"
leaf ca-leaf-by-intermediate intermediate "$san
$ca"
leaf expired-ca-leaf root "$san
$ca" "" "$expired"
leaf ca-leaf-by-no-sign-intermediate no-sign-intermediate "$san
$ca"
under constrained-intermediate root "$ca
$signs
nameConstraints=critical,permitted;DNS:example.org"
leaf leaf-by-constrained-intermediate constrained-intermediate "$plain"
leaf ca-leaf-by-constrained-intermediate constrained-intermediate "$san
$ca"

# Several faults at once.
leaf expired-leaf root "$plain" "" "$expired"
leaf expired-leaf-by-intermediate intermediate "$plain" "" "$expired"
leaf expired-client-leaf root "$plain
extendedKeyUsage=clientAuth" "" "$expired"
leaf client-leaf-by-intermediate intermediate "$plain
extendedKeyUsage=clientAuth"
leaf client-leaf-by-expired-intermediate expired-intermediate "$plain
extendedKeyUsage=clientAuth"
leaf client-leaf-by-no-sign-intermediate no-sign-intermediate "$plain
extendedKeyUsage=clientAuth"
issue expired-self-signed leaf /CN=localhost self - "$san
$leaf" "$expired"
mv all "$here/trust-certs.pem"
