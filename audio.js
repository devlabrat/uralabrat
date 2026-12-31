const audio = document.querySelector('#background-audio');
const audioContext = new AudioContext();
const source = audioContext.createMediaElementSource(audio);
const gain = audioContext.createGain();
gain.gain.value = 0.18;
source.connect(gain).connect(audioContext.destination);

async function startBackgroundAudio() {
  try {
    await Promise.all([audioContext.resume(), audio.play()]);
    document.removeEventListener('click', startBackgroundAudio);
    document.removeEventListener('keydown', startBackgroundAudio);
  } catch (error) {
    if (error.name !== 'NotAllowedError') {
      console.warn('Could not start background audio', error);
    }
  }
}

// Browsers can require a user gesture before allowing audible playback.
document.addEventListener('click', startBackgroundAudio);
document.addEventListener('keydown', startBackgroundAudio);
startBackgroundAudio();
