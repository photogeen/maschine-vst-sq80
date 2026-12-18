#include <cstdio>
#include <cmath>
#include <algorithm>
#include <string>
#include <cstring>
#include <dlfcn.h>
#include "controls.h"
static std::string resources(){
 Dl_info info{};
 if(!dladdr((void*)&resources,&info))return "";
 std::string path(info.dli_fname);return path.substr(0,path.rfind('/'))+"/../Resources";
}

#include "engine.hpp"
#include "compat.hpp"
using namespace sq80;
struct Library {
 Program programs[80]{};
 int size=3;
 Library(){
  sq80compat::setContentDir(resources());
  waveBank.init();
  FILE*f=sq80compat::openFile("/sq80/presets.pcb","rb");
  if(f){
   uint8_t bytes[80][102];
   if(fread(bytes,102,80,f)==80 && fgetc(f)==EOF){
    for(int j=0;j<80;j++)decodePcb(bytes[j],programs[j]);
    size=40;
   }
   fclose(f);
  }
  if(size==3)for(int j=0;j<6;j++)programs[j]=preset(j);
 }
};
static const Library& library(){static const Library lib;return lib;}
extern "C" int cc_size(){return library().size;}
extern "C" const char* cc_label(int n){return library().programs[n].name;}
extern "C" int cc_field(int n,int i){
 const auto& p=library().programs[n];
 switch(i){
  case 3: return p.pan;
  case 4: return p.fc;
  case 5: return p.q;
  case 6: return p.kbd;
  case 7: return p.dca4;
  case 8: return p.osc[0].wave;
  case 9: return p.osc[0].oct;
  case 10: return p.osc[0].semi;
  case 11: return p.osc[0].fine;
  case 12: return p.osc[0].level;
  case 13: return p.osc[0].enable;
  case 14: return p.osc[0].fmAmt1;
  case 15: return p.osc[0].fmAmt2;
  case 16: return p.osc[1].wave;
  case 17: return p.osc[1].oct;
  case 18: return p.osc[1].semi;
  case 19: return p.osc[1].fine;
  case 20: return p.osc[1].level;
  case 21: return p.osc[1].enable;
  case 22: return p.osc[1].fmAmt1;
  case 23: return p.osc[1].fmAmt2;
  case 24: return p.osc[2].wave;
  case 25: return p.osc[2].oct;
  case 26: return p.osc[2].semi;
  case 27: return p.osc[2].fine;
  case 28: return p.osc[2].level;
  case 29: return p.osc[2].enable;
  case 30: return p.osc[2].fmAmt1;
  case 31: return p.osc[2].fmAmt2;
  case 32: return p.env[0].l1;
  case 33: return p.env[0].l2;
  case 34: return p.env[0].l3;
  case 35: return p.env[0].lv;
  case 36: return p.env[0].t1;
  case 37: return p.env[0].t2;
  case 38: return p.env[0].t3;
  case 39: return p.env[0].t4;
  case 40: return p.env[1].l1;
  case 41: return p.env[1].l2;
  case 42: return p.env[1].l3;
  case 43: return p.env[1].lv;
  case 44: return p.env[1].t1;
  case 45: return p.env[1].t2;
  case 46: return p.env[1].t3;
  case 47: return p.env[1].t4;
  case 48: return p.env[2].l1;
  case 49: return p.env[2].l2;
  case 50: return p.env[2].l3;
  case 51: return p.env[2].lv;
  case 52: return p.env[2].t1;
  case 53: return p.env[2].t2;
  case 54: return p.env[2].t3;
  case 55: return p.env[2].t4;
  case 56: return p.env[3].l1;
  case 57: return p.env[3].l2;
  case 58: return p.env[3].l3;
  case 59: return p.env[3].lv;
  case 60: return p.env[3].t1;
  case 61: return p.env[3].t2;
  case 62: return p.env[3].t3;
  case 63: return p.env[3].t4;
  case 64: return p.lfo[0].freq;
  case 65: return p.lfo[0].wave;
  case 66: return p.lfo[0].l1;
  case 67: return p.lfo[0].delay;
  case 68: return p.lfo[0].l2;
  case 69: return p.lfo[0].reset;
  case 70: return p.lfo[0].human;
  case 71: return p.lfo[0].mod;
  case 72: return p.lfo[1].freq;
  case 73: return p.lfo[1].wave;
  case 74: return p.lfo[1].l1;
  case 75: return p.lfo[1].delay;
  case 76: return p.lfo[1].l2;
  case 77: return p.lfo[1].reset;
  case 78: return p.lfo[1].human;
  case 79: return p.lfo[1].mod;
  case 80: return p.lfo[2].freq;
  case 81: return p.lfo[2].wave;
  case 82: return p.lfo[2].l1;
  case 83: return p.lfo[2].delay;
  case 84: return p.lfo[2].l2;
  case 85: return p.lfo[2].reset;
  case 86: return p.lfo[2].human;
  case 87: return p.lfo[2].mod;
  case 88: return p.sync;
  case 89: return p.am;
  case 90: return p.mono;
  case 91: return p.cycle;
  case 92: return p.glide;
  case 96: return p.fcAmt1;
  case 97: return p.fcSrc1;
  case 98: return p.fcAmt2;
  case 99: return p.fcSrc2;
  case 100: return p.envRestart;
  case 101: return p.oscRestart;
  case 102: return p.voiceRestart;
  default:return 0;
 }
}
struct Core{
 Engine e;
 Core(){library();e.init();}
 void recall(int j){e.setProgram(library().programs[j]);}
 void set(int i,double v){auto& p=e.program();int y=lround(v);switch(i){
 case 3:p.pan=y;break;
case 4:p.fc=y;break;
case 5:p.q=y;break;
case 6:p.kbd=y;break;
case 7:p.dca4=y;break;
case 8:p.osc[0].wave=y;break;
case 9:p.osc[0].oct=y;break;
case 10:p.osc[0].semi=y;break;
case 11:p.osc[0].fine=y;break;
case 12:p.osc[0].level=y;break;
case 13:p.osc[0].enable=y;break;
case 14:p.osc[0].fmAmt1=y;break;
case 15:p.osc[0].fmAmt2=y;break;
case 16:p.osc[1].wave=y;break;
case 17:p.osc[1].oct=y;break;
case 18:p.osc[1].semi=y;break;
case 19:p.osc[1].fine=y;break;
case 20:p.osc[1].level=y;break;
case 21:p.osc[1].enable=y;break;
case 22:p.osc[1].fmAmt1=y;break;
case 23:p.osc[1].fmAmt2=y;break;
case 24:p.osc[2].wave=y;break;
case 25:p.osc[2].oct=y;break;
case 26:p.osc[2].semi=y;break;
case 27:p.osc[2].fine=y;break;
case 28:p.osc[2].level=y;break;
case 29:p.osc[2].enable=y;break;
case 30:p.osc[2].fmAmt1=y;break;
case 31:p.osc[2].fmAmt2=y;break;
case 32:p.env[0].l1=y;break;
case 33:p.env[0].l2=y;break;
case 34:p.env[0].l3=y;break;
case 35:p.env[0].lv=y;break;
case 36:p.env[0].t1=y;break;
case 37:p.env[0].t2=y;break;
case 38:p.env[0].t3=y;break;
case 39:p.env[0].t4=y;break;
case 40:p.env[1].l1=y;break;
case 41:p.env[1].l2=y;break;
case 42:p.env[1].l3=y;break;
case 43:p.env[1].lv=y;break;
case 44:p.env[1].t1=y;break;
case 45:p.env[1].t2=y;break;
case 46:p.env[1].t3=y;break;
case 47:p.env[1].t4=y;break;
case 48:p.env[2].l1=y;break;
case 49:p.env[2].l2=y;break;
case 50:p.env[2].l3=y;break;
case 51:p.env[2].lv=y;break;
case 52:p.env[2].t1=y;break;
case 53:p.env[2].t2=y;break;
case 54:p.env[2].t3=y;break;
case 55:p.env[2].t4=y;break;
case 56:p.env[3].l1=y;break;
case 57:p.env[3].l2=y;break;
case 58:p.env[3].l3=y;break;
case 59:p.env[3].lv=y;break;
case 60:p.env[3].t1=y;break;
case 61:p.env[3].t2=y;break;
case 62:p.env[3].t3=y;break;
case 63:p.env[3].t4=y;break;
case 64:p.lfo[0].freq=y;break;
case 65:p.lfo[0].wave=y;break;
case 66:p.lfo[0].l1=y;break;
case 67:p.lfo[0].delay=y;break;
case 68:p.lfo[0].l2=y;break;
case 69:p.lfo[0].reset=y;break;
case 70:p.lfo[0].human=y;break;
case 71:p.lfo[0].mod=y;break;
case 72:p.lfo[1].freq=y;break;
case 73:p.lfo[1].wave=y;break;
case 74:p.lfo[1].l1=y;break;
case 75:p.lfo[1].delay=y;break;
case 76:p.lfo[1].l2=y;break;
case 77:p.lfo[1].reset=y;break;
case 78:p.lfo[1].human=y;break;
case 79:p.lfo[1].mod=y;break;
case 80:p.lfo[2].freq=y;break;
case 81:p.lfo[2].wave=y;break;
case 82:p.lfo[2].l1=y;break;
case 83:p.lfo[2].delay=y;break;
case 84:p.lfo[2].l2=y;break;
case 85:p.lfo[2].reset=y;break;
case 86:p.lfo[2].human=y;break;
case 87:p.lfo[2].mod=y;break;
case 88:p.sync=y;break;
case 89:p.am=y;break;
case 90:p.mono=y;break;
case 91:p.cycle=y;break;
case 92:p.glide=y;break;
case 96:p.fcAmt1=y;break;
case 97:p.fcSrc1=y;break;
case 98:p.fcAmt2=y;break;
case 99:p.fcSrc2=y;break;
case 100:p.envRestart=y;break;
case 101:p.oscRestart=y;break;
case 102:p.voiceRestart=y;break;

 }}
 void midi(const uint8_t*m){
  auto a=m[1],b=m[2];switch(m[0]&240){
   case 144:e.noteOn(a,b);break;case 128:e.noteOff(a);break;case 224:e.setBend(a+128*b-8192);break;
   case 176:if(a>=120)e.allNotesOff();else if(a==1||a==64)e.setController(a==1?M_WHEEL:M_PEDAL,b);else e.setCc(a,b);break;
  }
 }
 void render(float*out,int n){int16_t b[256];e.render(b,n);for(int i=0;i<2*n;i++)out[i]=b[i]/32768.f;}
};
struct Synth:Core{
 double ratio=1,phase=0,bpm=0;bool running=false;float level=1,pan=.5,prev[2]{},next[2]{};
};
extern "C" {
Synth* ju_new(){return new Synth{};}
void ju_drop(Synth*p){delete p;}
void ju_newrate(Synth*p,double rate){p->ratio=(MODEL==3?38461.5384615:44100.)/rate;p->phase=0;}
void ju_recall(Synth*p,int j){p->recall(j);}
void ju_set(Synth*p,int i,float x){
 auto k=keys[i];double v=lo[i]+x*(hi[i]-lo[i]);int value=lround(v);
 if(!strcmp(k,"level"))p->level=v;
 else if(MODEL!=3&&!strcmp(k,"pan"))p->pan=x;
 else if(!strcmp(k,"panic")||!strcmp(k,"mod")||!strcmp(k,"pitch")||!strcmp(k,"pedal")){
  uint8_t m[3]={176,1,(uint8_t)value};
  if(*k=='p'&&k[1]=='i'){value+=8192;m[0]=224;m[1]=value&127;m[2]=value>>7;}
  if(*k=='p'&&k[1]=='e'){m[1]=64;m[2]=127*value;}
  if(*k=='p'&&k[1]=='a'){if(!value)return;m[1]=123;m[2]=0;}
  p->midi(m);
 }else p->set(i,v);
}
void ju_midi(Synth*p,const uint8_t*m){p->midi(m);}
void ju_song(Synth*p,double beat,double bpm,int playing){
}
void ju_render(Synth*p,float*l,float*r,int n){
 unsigned csr=__builtin_ia32_stmxcsr();__builtin_ia32_ldmxcsr(csr|0x8040);
 float b[256]{};int count=int(p->phase+n*p->ratio);if(count)p->render(b,count);
 int j=0;float a=p->level*std::min(1.f,2-2*p->pan),z=p->level*std::min(1.f,2*p->pan);
 for(int i=0;i<n;i++){
  double t=p->phase+(i+1)*p->ratio;
  while(j<int(t)){for(int c=0;c<2;c++){p->prev[c]=p->next[c];p->next[c]=b[2*j+c];}j++;}
  float f=t-j;l[i]=a*(p->prev[0]+f*(p->next[0]-p->prev[0]));r[i]=z*(p->prev[1]+f*(p->next[1]-p->prev[1]));
 }
 p->phase+=n*p->ratio-count;__builtin_ia32_ldmxcsr(csr);
}
}
#if defined(__linux__) && defined(__GLIBC__)
extern "C" void* __dso_handle;
extern "C" void __cxa_finalize(void*);
__attribute__((destructor)) static void finalize_module(){__cxa_finalize(&__dso_handle);}
#endif
