# Records the raw voice lines with the speech voice built into Windows. The game turns them demonic at startup.
# To record only some lines: record.ps1 -Only two_twos, rip_it
param([string[]]$Only)
Add-Type -AssemblyName System.Speech
$s = New-Object System.Speech.Synthesis.SpeechSynthesizer
$s.SelectVoiceByHints('Male')
$fmt = New-Object System.Speech.AudioFormat.SpeechAudioFormatInfo(22050, 'Sixteen', 'Mono')
$lines = [ordered]@{
  get_gunked = 'Get, gunked!'; yolo = 'Yoh, low!'; douglas = 'Douglas!'; trippy_nicky = 'Trippy, Nicky!'; red_gold = 'Red, gold!'
  doogle = 'Doogul!'; mr_poopy_butthole = 'Mister, Poopy, Butt hole!'; feed_me = 'Feed, me!'; nasty = 'Nasty!'; disgusting = 'Disgusting!'; yee = 'Yee!'; boi = 'Boy!'
  tripular_nicholas = 'Trippular, Nicholas!'; dougie_dee = 'Duggy, Dee!'; peener = 'Hold onto your, peener!'; gnar_gar = '<phoneme alphabet="ipa" ph="nɑɹ">narr</phoneme>, <phoneme alphabet="ipa" ph="ɡɑɹ">garr</phoneme>!'
  sicko_mode = 'Sicko, mode!'; funky_buttluvin = 'Funky, butt loving!'; leaping_lizards = 'Leaping, lizards!'; holy_connoli = 'Holy, cannoli!'; frick = 'Frick!'
  # The voice spells out 'poo' as P-O-O, so it has to be 'pooh'.
  two_twos = 'Two twos, my, pooh, poohs!'; rip_it = 'Rip it!'; data_centers = 'Data centers?'; ligma = 'Ligma!'
  bush_league = 'Bush league!'; after_school = "This ain't no, after school special!"
  three_threes = 'Three threes, my, pee, pees!'; lick_you = 'Let me lick you!'; five_fives = 'Five fives, my<break time="120ms"/>sweet, thighs!'; why_we_play = 'This is why, we play, the game!'; tardo_mode = 'Tar doh mode!'; ten_tens = 'Ten tens, in my, rear ends!'
  # Spelled 'Gunknado' it comes out as gunk-NAH-doh. This rhymes with tornado.
  gunknado = 'Gunk naydoh!'
}
foreach ($k in $lines.Keys) {
  if ($Only -and $k -notin $Only) { continue }
  $text = $lines[$k] -replace ',', '<break time="40ms"/>'
  $s.SetOutputToWaveFile("$PSScriptRoot\$k.wav", $fmt)
  $s.SpeakSsml("<speak version='1.0' xmlns='http://www.w3.org/2001/10/synthesis' xml:lang='en-US'><prosody rate='+5%' pitch='-5%' volume='x-loud'><emphasis level='strong'>$text</emphasis></prosody></speak>")
}
$s.Dispose()
