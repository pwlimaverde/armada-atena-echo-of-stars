#!/usr/bin/env bash
# Instala o APK no emulador ligado, abre, toca na tela e confere. Uso: conferir_apk.sh <apk> <pasta das fotos>
# ENDERECO e SEM_SECRETS vêm do workflow apk-android.yml. Nada aqui mostra o endereço.
set -euo pipefail

apk=$1
telas=$2
app=com.armadaatena.eco
mkdir -p "$telas"

falhar() { echo "FALHOU: $1"; exit 1; }
foto() { adb exec-out screencap -p > "$telas/$1.png"; }
vivo() { adb shell pidof "$app" > /dev/null; }
teclado() { adb shell dumpsys input_method | grep -q "mInputShown=true"; }

# O registro vira artefato público: nem o nome do servidor pode estar nele.
guardar_registro() {
  adb logcat -d -v brief > "$telas/../registro.txt"
  if [ -n "${ENDERECO:-}" ]; then
    nome=${ENDERECO#https://}; nome=${nome%%[:/]*}
    if grep -qF -- "$nome" "$telas/../registro.txt"; then falhar "o registro mostra o servidor"; fi
  fi
  grep -iE "godot|armadaatena|AndroidRuntime|DEBUG|libc" "$telas/../registro.txt" > "$telas/$1.txt" || true
}
trap 'foto ao_sair || true; guardar_registro ao_sair || true' EXIT

abrir() {
  adb logcat -c
  adb shell am start -W -n "$(adb shell cmd package resolve-activity --brief "$app" | tail -1)" > /dev/null
  # O Godot escreve a versão ao começar a desenhar.
  for _ in $(seq 60); do
    if adb logcat -d | grep -qE "(Vulkan|OpenGL).*(Forward Mobile|Compatibility)"; then break; fi
    sleep 1
  done
  sleep 10
  vivo || falhar "o jogo fechou ao abrir"
}

# A proporção do Galaxy S24 Ultra em uma tela menor: aqui, quem desenha é o processador.
adb shell wm size 720x1560
adb shell wm density 280
adb shell settings put secure show_ime_with_hard_keyboard 1
adb root > /dev/null; sleep 3; adb wait-for-device

adb install -r "$apk"
abrir
foto 1_primeira_vez
adb logcat -d | grep -E "Vulkan|OpenGL" | head -3
guardar_registro 1_primeira_vez
if grep -E "SCRIPT ERROR|FATAL|signal [0-9]+ \(SIG" "$telas/1_primeira_vez.txt"; then falhar "erro ao abrir"; fi
echo "CONFERIDO ${0##*/}"
