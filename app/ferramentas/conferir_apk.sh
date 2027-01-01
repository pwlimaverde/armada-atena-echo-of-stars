#!/usr/bin/env bash
# Instala o APK no emulador ligado, abre, toca na tela e confere. Uso: conferir_apk.sh <apk> <pasta das fotos>
# ENDERECO e SEM_SECRETS vêm do workflow apk-android.yml. Nada aqui mostra o endereço.
set -euo pipefail

apk=$1
telas=$2
app=com.armadaatena.eco
mkdir -p "$telas"
extras=()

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
  adb shell am start -W -n "$(adb shell cmd package resolve-activity --brief "$app" | tail -1)" "${extras[@]}" > /dev/null
  # O Godot escreve a versão ao começar a desenhar.
  for _ in $(seq 60); do
    if adb logcat -d | grep -qE "(Vulkan|OpenGL).*(Forward Mobile|Compatibility)"; then break; fi
    sleep 1
  done
  sleep 10
  vivo || falhar "o jogo fechou ao abrir"
}

# No primeiro uso da tela cheia, o Android mostra um aviso por cima.
adb shell settings put secure immersive_mode_confirmations confirmed
adb root > /dev/null; sleep 3; adb wait-for-device
adb install -r "$apk"

adb shell wm size 720x1560
adb shell wm density 280
adb shell settings put secure show_ime_with_hard_keyboard 1
abrir
sleep 15; foto 0_vulkan; adb logcat -d | grep -c "present to Vulkan" || true
adb logcat -d | grep -iE " godot  *:|lavapipe|llvmpipe" | head -12 || true
adb shell am force-stop $app
# O root abre a atividade interna, que aceita opções do Godot.
adb shell am start -W -n $app/com.godot.game.GodotApp --esa command_line_params "--rendering-method,gl_compatibility" || true
sleep 40; foto 1_opengl
adb logcat -d | grep -iE " godot  *:" | tail -12 || true
if teclado; then echo "o teclado abriu sozinho"; fi
adb shell input tap 360 1000; sleep 5; foto 2_toque
teclado && echo "teclado aberto" || echo "TECLADO NAO ABRIU"
adb shell input text Nova; sleep 4; foto 3_teclado
adb shell input keyevent KEYCODE_BACK; sleep 4; foto 4_voltar
vivo && echo "vivo depois de voltar" || echo "fechou ao voltar"
adb emu rotate; sleep 8; foto 5_deitada
echo "CONFERIDO ${0##*/}"
