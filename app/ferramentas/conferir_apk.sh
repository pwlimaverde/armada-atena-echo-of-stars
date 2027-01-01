#!/usr/bin/env bash
# Instala o APK no emulador ligado, abre, toca na tela e confere. Uso: conferir_apk.sh <apk> <apk de teste> <pasta das fotos>
# ENDERECO e SEM_SECRETS vêm do workflow apk-android.yml. Nada aqui mostra o endereço.
set -euo pipefail

apk=$1
teste=$2
telas=$3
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

# Espera um texto do jogo no registro.
esperar() {
  for _ in $(seq "$2"); do
    if adb logcat -d -s godot:V | grep -qE "$1"; then return 0; fi
    sleep 1
  done
  return 1
}

abrir() {
  adb logcat -c
  adb shell am start -W -n "$app/com.godot.game.GodotAppLauncher" > /dev/null
}

# O root abre a atividade interna, que aceita opções do Godot. O OpenGL é mais leve sem placa de vídeo.
abrir_em_opengl() {
  adb logcat -c
  adb shell am start -W -n "$app/com.godot.game.GodotApp" --esa command_line_params "--rendering-method,gl_compatibility" > /dev/null
  esperar "OpenGL API" 90 || falhar "não desenhou"
  sleep 20
}

adb shell settings put secure immersive_mode_confirmations confirmed
adb root > /dev/null; sleep 3; adb wait-for-device
# A proporção do Galaxy S24 Ultra, em uma tela menor.
adb shell wm size 720x1560
adb shell wm density 280
adb shell settings put secure show_ime_with_hard_keyboard 1
# O Android refaz as telas abertas depois da troca de tamanho, e isso fecharia o jogo.
sleep 30

adb install -r "$apk"
# Logo depois da primeira instalação, o Android ainda refaz as telas abertas.
sleep 20
adb shell am get-config | head -1
adb shell dumpsys input | grep -iE "^ +[0-9]+: |KeyboardType|Classes|IsExternal" | head -60 || true
cat "$RUNNER_TEMP"/avd/celular.avd/hardware-qemu.ini | grep -i keyboard
abrir
esperar "Vulkan .* Forward Mobile" 60 || falhar "não abriu com o renderizador do projeto"
sleep 20; vivo || falhar "fechou"
foto 1_vulkan; adb logcat -d | grep -c "present to Vulkan" || true
adb shell am force-stop $app

if [ "${SEM_SECRETS:-}" != true ]; then
  dono=$(adb shell stat -c %U /data/data/$app/files)
  adb shell "printf conta-que-nao-existe > /data/data/$app/files/conta.token; chown $dono:$dono /data/data/$app/files/conta.token"
  abrir_em_opengl
  foto 2_servidor_do_jogo
  esperar token_invalido 20 && echo "o servidor respondeu" || echo "SEM RESPOSTA"
  adb logcat -d -s godot:V | tail -5
  adb shell am force-stop $app
  adb shell rm /data/data/$app/files/conta.token
fi

adb install -r "$teste"
abrir_em_opengl
foto 3_abertura
if teclado; then echo "O TECLADO ABRIU SOZINHO"; fi
adb shell input tap 360 968; sleep 5; foto 4_teclado
teclado && echo "teclado aberto" || echo "TECLADO NAO ABRIU"
adb shell input text Nova; sleep 3; foto 5_nome
if teclado; then adb shell input keyevent KEYCODE_BACK; fi; sleep 4; foto 6_teclado_fechado
vivo && echo "vivo depois de fechar o teclado" || echo "FECHOU"
adb shell input tap 190 1072; sleep 12; foto 7_conta
for i in 1 2 3; do sleep 8; foto "8_depois_$i"; done
adb emu rotate; sleep 6; foto 9_deitada
adb emu rotate; adb emu rotate; adb emu rotate; sleep 6
adb shell input keyevent KEYCODE_BACK; sleep 6; foto 9_voltar
adb shell input keyevent KEYCODE_BACK; sleep 6; foto 9_voltar2
adb logcat -d -s godot:V | tail -30
echo "CONFERIDO ${0##*/}"
