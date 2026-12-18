const N:usize=104;const SLOT:usize=1;
static SPECS:[Spec;N]=[
Spec{key:"bank",name:"BANK",lo:0.0,hi:1.0,options:&["INTERNALS", "ESSNTIAL 1"],stepped:true},
Spec{key:"preset",name:"PRESET",lo:0.0,hi:39.0,options:&[],stepped:true},
Spec{key:"level",name:"MASTER",lo:0.0,hi:1.5,options:&[],stepped:false},
Spec{key:"pan",name:"BALANCE",lo:0.0,hi:15.0,options:&[],stepped:true},
Spec{key:"fc",name:"CUTOFF",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"q",name:"RESONANCE",lo:0.0,hi:31.0,options:&[],stepped:true},
Spec{key:"kbd",name:"KEY TRACK",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"dca4",name:"DCA 4",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[0].wave",name:"WAVE",lo:0.0,hi:74.0,options:&["SAW", "BELL", "SINE", "SQUARE", "PULSE", "NOISE1", "NOISE2", "NOISE3", "BASS", "PIANO", "EL PNO", "VOICE1", "VOICE2", "KICK", "REED", "ORGAN", "SYNTH1", "SYNTH2", "SYNTH3", "FORMT1", "FORMT2", "FORMT3", "FORMT4", "FORMT5", "PULSE2", "SQR 2", "4 OCTS", "PRIME", "BASS 2", "E PNO2", "OCTAVE", "OCT+5", "SAW 2", "TRIANG", "REED 2", "REED 3", "GRIT 1", "GRIT 2", "GRIT 3", "GLINT1", "GLINT2", "GLINT3", "CLAV", "BRASS", "STRING", "DIGIT1", "DIGIT2", "BELL 2", "ALIEN", "BREATH", "VOICE3", "STEAM", "METAL", "CHIME", "BOWING", "PICK 1", "PICK 2", "MALLET", "SLAP", "PLINK", "PLUCK", "PLUNK", "CLICK", "CHIFF", "THUMP", "LOGDRM", "KICK 2", "SNARE", "TOMTOM", "HI HAT", "DRUMS1", "DRUMS2", "DRUMS3", "DRUMS4", "DRUMS5"],stepped:true},
Spec{key:"osc[0].oct",name:"OCTAVE",lo:-3.0,hi:5.0,options:&[],stepped:true},
Spec{key:"osc[0].semi",name:"SEMI",lo:0.0,hi:11.0,options:&[],stepped:true},
Spec{key:"osc[0].fine",name:"FINE",lo:0.0,hi:31.0,options:&[],stepped:true},
Spec{key:"osc[0].level",name:"LEVEL",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[0].enable",name:"OSC[0].ENABLE",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"osc[0].fmAmt1",name:"FM 1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[0].fmAmt2",name:"FM 2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[1].wave",name:"WAVE",lo:0.0,hi:74.0,options:&["SAW", "BELL", "SINE", "SQUARE", "PULSE", "NOISE1", "NOISE2", "NOISE3", "BASS", "PIANO", "EL PNO", "VOICE1", "VOICE2", "KICK", "REED", "ORGAN", "SYNTH1", "SYNTH2", "SYNTH3", "FORMT1", "FORMT2", "FORMT3", "FORMT4", "FORMT5", "PULSE2", "SQR 2", "4 OCTS", "PRIME", "BASS 2", "E PNO2", "OCTAVE", "OCT+5", "SAW 2", "TRIANG", "REED 2", "REED 3", "GRIT 1", "GRIT 2", "GRIT 3", "GLINT1", "GLINT2", "GLINT3", "CLAV", "BRASS", "STRING", "DIGIT1", "DIGIT2", "BELL 2", "ALIEN", "BREATH", "VOICE3", "STEAM", "METAL", "CHIME", "BOWING", "PICK 1", "PICK 2", "MALLET", "SLAP", "PLINK", "PLUCK", "PLUNK", "CLICK", "CHIFF", "THUMP", "LOGDRM", "KICK 2", "SNARE", "TOMTOM", "HI HAT", "DRUMS1", "DRUMS2", "DRUMS3", "DRUMS4", "DRUMS5"],stepped:true},
Spec{key:"osc[1].oct",name:"OCTAVE",lo:-3.0,hi:5.0,options:&[],stepped:true},
Spec{key:"osc[1].semi",name:"SEMI",lo:0.0,hi:11.0,options:&[],stepped:true},
Spec{key:"osc[1].fine",name:"FINE",lo:0.0,hi:31.0,options:&[],stepped:true},
Spec{key:"osc[1].level",name:"LEVEL",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[1].enable",name:"OSC[1].ENABLE",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"osc[1].fmAmt1",name:"FM 1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[1].fmAmt2",name:"FM 2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[2].wave",name:"WAVE",lo:0.0,hi:74.0,options:&["SAW", "BELL", "SINE", "SQUARE", "PULSE", "NOISE1", "NOISE2", "NOISE3", "BASS", "PIANO", "EL PNO", "VOICE1", "VOICE2", "KICK", "REED", "ORGAN", "SYNTH1", "SYNTH2", "SYNTH3", "FORMT1", "FORMT2", "FORMT3", "FORMT4", "FORMT5", "PULSE2", "SQR 2", "4 OCTS", "PRIME", "BASS 2", "E PNO2", "OCTAVE", "OCT+5", "SAW 2", "TRIANG", "REED 2", "REED 3", "GRIT 1", "GRIT 2", "GRIT 3", "GLINT1", "GLINT2", "GLINT3", "CLAV", "BRASS", "STRING", "DIGIT1", "DIGIT2", "BELL 2", "ALIEN", "BREATH", "VOICE3", "STEAM", "METAL", "CHIME", "BOWING", "PICK 1", "PICK 2", "MALLET", "SLAP", "PLINK", "PLUCK", "PLUNK", "CLICK", "CHIFF", "THUMP", "LOGDRM", "KICK 2", "SNARE", "TOMTOM", "HI HAT", "DRUMS1", "DRUMS2", "DRUMS3", "DRUMS4", "DRUMS5"],stepped:true},
Spec{key:"osc[2].oct",name:"OCTAVE",lo:-3.0,hi:5.0,options:&[],stepped:true},
Spec{key:"osc[2].semi",name:"SEMI",lo:0.0,hi:11.0,options:&[],stepped:true},
Spec{key:"osc[2].fine",name:"FINE",lo:0.0,hi:31.0,options:&[],stepped:true},
Spec{key:"osc[2].level",name:"LEVEL",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[2].enable",name:"OSC[2].ENABLE",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"osc[2].fmAmt1",name:"FM 1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"osc[2].fmAmt2",name:"FM 2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].l1",name:"L1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].l2",name:"L2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].l3",name:"L3",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].lv",name:"LV",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].t1",name:"T1",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].t2",name:"T2",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].t3",name:"T3",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[0].t4",name:"T4",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].l1",name:"L1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].l2",name:"L2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].l3",name:"L3",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].lv",name:"LV",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].t1",name:"T1",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].t2",name:"T2",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].t3",name:"T3",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[1].t4",name:"T4",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].l1",name:"L1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].l2",name:"L2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].l3",name:"L3",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].lv",name:"LV",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].t1",name:"T1",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].t2",name:"T2",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].t3",name:"T3",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[2].t4",name:"T4",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].l1",name:"L1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].l2",name:"L2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].l3",name:"L3",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].lv",name:"LV",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].t1",name:"T1",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].t2",name:"T2",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].t3",name:"T3",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"env[3].t4",name:"T4",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[0].freq",name:"RATE",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[0].wave",name:"WAVE",lo:0.0,hi:3.0,options:&["Tri", "Saw", "Square", "Noise"],stepped:true},
Spec{key:"lfo[0].l1",name:"START",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[0].delay",name:"DELAY",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[0].l2",name:"END",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[0].reset",name:"LFO[0].RESET",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"lfo[0].human",name:"LFO[0].HUMAN",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"lfo[0].mod",name:"MOD SRC",lo:0.0,hi:15.0,options:&[],stepped:true},
Spec{key:"lfo[1].freq",name:"RATE",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[1].wave",name:"WAVE",lo:0.0,hi:3.0,options:&["Tri", "Saw", "Square", "Noise"],stepped:true},
Spec{key:"lfo[1].l1",name:"START",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[1].delay",name:"DELAY",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[1].l2",name:"END",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[1].reset",name:"LFO[1].RESET",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"lfo[1].human",name:"LFO[1].HUMAN",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"lfo[1].mod",name:"MOD SRC",lo:0.0,hi:15.0,options:&[],stepped:true},
Spec{key:"lfo[2].freq",name:"RATE",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[2].wave",name:"WAVE",lo:0.0,hi:3.0,options:&["Tri", "Saw", "Square", "Noise"],stepped:true},
Spec{key:"lfo[2].l1",name:"START",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[2].delay",name:"DELAY",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[2].l2",name:"END",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"lfo[2].reset",name:"LFO[2].RESET",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"lfo[2].human",name:"LFO[2].HUMAN",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"lfo[2].mod",name:"MOD SRC",lo:0.0,hi:15.0,options:&[],stepped:true},
Spec{key:"sync",name:"SYNC",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"am",name:"AM",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"mono",name:"MONO",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"cycle",name:"CYCLE",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"glide",name:"GLIDE",lo:0.0,hi:63.0,options:&[],stepped:true},
Spec{key:"mod",name:"MOD WHEEL",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"pitch",name:"PITCH",lo:-8192.0,hi:8191.0,options:&[],stepped:true},
Spec{key:"pedal",name:"PEDAL",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"fcAmt1",name:"DEPTH 1",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"fcSrc1",name:"SOURCE 1",lo:0.0,hi:15.0,options:&[],stepped:true},
Spec{key:"fcAmt2",name:"DEPTH 2",lo:-63.0,hi:63.0,options:&[],stepped:true},
Spec{key:"fcSrc2",name:"SOURCE 2",lo:0.0,hi:15.0,options:&[],stepped:true},
Spec{key:"envRestart",name:"ENVRESTART",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"oscRestart",name:"OSCRESTART",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"voiceRestart",name:"VOICERESTART",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"panic",name:"PANIC",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
];
static PATCH:[bool;N]=[false, false, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, false, false, false, true, true, true, true, true, true, true, false];

extern "C" {
 fn cc_size()->i32;
 fn cc_label(n:i32)->*const c_char;
 fn cc_field(n:i32,i:i32)->i32;
}
fn count()->usize{unsafe{cc_size() as usize}}
fn bank_name(b:usize)->&'static str{
 if count()<10 {["START A","START B"][b]} else {SPECS[0].options[b]}
}
static NAMES:std::sync::LazyLock<Vec<String>>=std::sync::LazyLock::new(||{
 (0..count()*2).map(|j|{
 let s=unsafe{std::ffi::CStr::from_ptr(cc_label(j as i32))}.to_string_lossy();
 let label:String=s.chars().filter(|x|x.is_ascii_graphic()||*x==' ').collect();
 if label.trim().is_empty(){format!("Sound {}",j%count()+1)}else{label.trim().to_owned()}
 }).collect()
});
static BANK:std::sync::LazyLock<Vec<[f64;N]>>=std::sync::LazyLock::new(||{
 (0..count()*2).map(|j| std::array::from_fn(|i|{
 let p=&SPECS[i];
 if i==0{return (j/count()) as f64}
 if i==1{return (j%count()) as f64/(count()-1) as f64}
 let x=match p.key{
 "level"=>0.82,"pitch"|"mod"|"panic"|"pedal"|"quality"=>0.,
 _=>unsafe{cc_field(j as i32,i as i32) as f64}
 };
 ((x-p.lo)/(p.hi-p.lo)).clamp(0.,1.)
 })).collect()
});
fn publish(){
 use std::io::Write;
 use std::os::unix::fs::OpenOptionsExt;
 let path="/tmp/creativecave-sq80-v1.tsv";
 let temp=format!("{path}.{}",std::process::id());
 if let Ok(mut f)=std::fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&temp){
 let rows=(0..2).map(|b|format!("{}\t{}\n",bank_name(b),NAMES[b*count()..(b+1)*count()].join("\t"))).collect::<String>();
 if f.write_all(rows.as_bytes()).is_ok(){let _=std::fs::rename(&temp,path);}
 let _=std::fs::remove_file(temp);
 }
}
