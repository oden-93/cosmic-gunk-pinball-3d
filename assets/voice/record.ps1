# Records the raw voice lines with the speech voice built into Windows. The game turns them demonic at startup.
Add-Type -AssemblyName System.Speech
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
$s.SelectVoiceByHints('Male')
$fmt = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(22050, 'Sixteen', 'Mono')
$lines = [ordered]@{
  get_gunked = 'Get, gunked!'; yolo = 'Yoh, low!'; douglas = 'Douglas!'; trippy_nicky = 'Trippy, Nicky!'; red_gold = 'Red, gold!'
  doogle = 'Doogul!'; mr_poopy_butthole = 'Mister, Poopy, Butt hole!'; feed_me = 'Feed, me!'; nasty = 'Nasty!'; disgusting = 'Disgusting!'; yee = 'Yee!'; boi = 'Boy!'
}
foreach ($k in $lines.Keys) {
  $text = $lines[$k] -replace ',', '<break time="40ms"/>'
  $s.SetOutputToWaveFile("$PSScriptRoot\$k.wav", $fmt)
  $s.SpeakSsml("<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='en-US'><prosody rate='+5%' pitch='-5%' volume='x-loud'><emphasis level='strong'>$text</emphasis></prosody></speak>")
}
$s.Dispose()
