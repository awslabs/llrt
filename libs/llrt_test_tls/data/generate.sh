#! /bin/bash

# Usage: ./generate.sh          regenerates the server and client certificates and the keys
#        ./generate.sh client   regenerates only the client certificates
#        ./generate.sh keys     regenerates only the encrypted EC keys

# Client certificates for mutual TLS tests. They have their own CA, so they
# can be regenerated without changing the server certificates.
generate_client() {
  # Generate the Client CA private key and certificate
  openssl req -x509 -newkey rsa:2048 -keyout client-ca.key -out client-ca.pem -days 3650 -nodes -subj "/CN=Test Client CA"

  # Generate the client private key and CSR
  openssl genrsa -out client.key 2048
  openssl req -new -key client.key -out client.csr -subj "/CN=Test Client"

  # Sign the client certificate with the Client CA, for client authentication only
  echo "extendedKeyUsage = clientAuth" > client-extensions.cnf
  openssl x509 -req -in client.csr -CA client-ca.pem -CAkey client-ca.key -CAcreateserial -out client.pem -days 3650 -sha256 -extfile client-extensions.cnf

  # The client key encrypted with a passphrase: PKCS#8 with OpenSSL's defaults,
  # and the traditional OpenSSL format
  openssl pkcs8 -topk8 -in client.key -passout pass:pässphrase -out client-encrypted.key
  openssl rsa -in client.key -traditional -aes256 -passout pass:pässphrase -out client-encrypted-traditional.key

  # Clean up temporary files
  rm client.csr client-ca.key client-ca.srl client-extensions.cnf
}

# A small EC key encrypted with the HMAC-SHA1 PRF and with scrypt, and with
# HMAC-MD5 and 3DES, which the rustls backends don't support
generate_keys() {
  openssl genpkey -algorithm EC -pkeyopt ec_paramgen_curve:P-256 -out ec.key
  openssl pkcs8 -topk8 -in ec.key -v2prf hmacWithSHA1 -passout pass:pässphrase -out ec-encrypted-hmac-sha1.key
  openssl pkcs8 -topk8 -in ec.key -scrypt -passout pass:pässphrase -out ec-encrypted-scrypt.key
  openssl pkcs8 -topk8 -in ec.key -v2prf hmacWithMD5 -passout pass:pässphrase -out ec-encrypted-hmac-md5.key
  openssl pkcs8 -topk8 -in ec.key -v2 des3 -passout pass:pässphrase -out ec-encrypted-des3.key
}

if [ "$1" = "client" ]; then
  generate_client
  exit 0
fi

if [ "$1" = "keys" ]; then
  generate_keys
  exit 0
fi

# Generate the Root CA private key and certificate
openssl req -x509 -newkey rsa:4096 -keyout root.key -out root.pem -days 3650 -nodes -subj "/CN=Test Root CA"

# Generate the server private key
openssl genrsa -out server.key 2048

# Generate a certificate signing request (CSR) for the server
openssl req -new -key server.key -out server.csr -subj "/CN=localhost"

# Create a configuration file for certificate extensions
cat > extensions.cnf << EOF
subjectAltName = IP:127.0.0.1, DNS:localhost
EOF

# Sign the server certificate with the Root CA, including the SAN extension
openssl x509 -req -in server.csr -CA root.pem -CAkey root.key -CAcreateserial -out server.pem -days 3650 -sha256 -extfile extensions.cnf

# Clean up temporary files
rm server.csr root.key root.srl extensions.cnf

generate_client
generate_keys
