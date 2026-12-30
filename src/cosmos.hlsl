// All geometry is generated in the vertex stage from instance IDs.
// Coordinates use +Y down, +Z toward the viewer. Depth is perspective-correct.
struct Body {
 float4 center; // camera-space center and world radius
 float4 material; // category, phase seed, ring radius, selection
 float4 tint; // category color and axial tilt
 float4 fx; // local interaction strength
};
cbuffer Universe : register(b0) {
 float4 viewport; // width, height, base scale, seconds
 float4 eye;      // orbit yaw, pitch, zoom, launch progress
 float4 focus;    // projected origin xy, sphere segments, detail
 float4 counts;   // background stars, central stars, companion stars, companions
 float4 transit; // approach strength and signed flight path
 Body bodies[128];
};
Texture2D field : register(t0);
Texture2D relief : register(t1);
SamplerState wrapSampler : register(s0);
#define clockTime viewport.w
#define PI 3.14159265
#define TAU 6.28318531
float2 rotate(float2 a,float t){
 float s,c; sincos(t,s,c);return float2(a.x*c-a.y*s,a.x*s+a.y*c);
}
float3 camera(float3 v){
 v.xz=rotate(v.xz,eye.x);
 v.yz=rotate(v.yz,-eye.y);
 return v;
}
float4 project(float3 v){
 float w=1-v.z/7;
 float2 xy=(focus.xy/viewport.xy*2-1)*w+v.xy*viewport.z*eye.z*2/viewport.xy;
 return float4(xy*float2(1,-1),0.50-v.z*0.095,w);
}
float2 quad(uint i){
 return float2(i==1||i==4||i==5,i==2||i==3||i==5);
}
float random(uint k){
 k^=k>>16;k*=0x7feb352d;k^=k>>15;k*=0x846ca68b;k^=k>>16;
 return (k&0xffffff)/16777216.;
}
float4 grain(float2 uv){return field.SampleLevel(wrapSampler,uv,0);}
struct Vertex{float4 pos:SV_POSITION;float2 uv:TEXCOORD0;float4 light:COLOR0;};
Vertex vsSky(uint i:SV_VertexID){
 Vertex o;o.uv=float2((i<<1)&2,i&2);o.pos=float4(o.uv*float2(2,-2)+float2(-1,1),0.999,1);
 o.light=1;return o;
}
float4 psSky(Vertex f):SV_TARGET{
 float2 v=f.uv-.5;
 float2 p=v*float2(viewport.x/viewport.y,1);
 float2 d=float2(sin(eye.x),eye.y)*.055+float2(.002,-.001)*clockTime;
 float2 q=p*.39+d;
 float2 g=grain(q*.56).rg-.5;
 float2 h=grain(q+g*.095).rg;
 float fil=grain(q*2.7+h*.12-d).r;
 float lane=abs(p.y-p.x*.44+g.x*.49+.09);
 float dust=pow(saturate(1-lane*1.65),3)*(h.g*.8+.17+fil*.56);
 float3 sky=float3(.009,.015,.039);
 sky+=lerp(float3(.075,.115,.20),float3(.136,.071,.193),h.r)*dust*(.18+abs(h.x-.47)*2.1);
 sky+=float3(.013,.032,.048)*saturate(g.y+.29);
 sky*=1-.66*smoothstep(.35,.8,length(v));
 if(eye.w<.85){
   float m=(1.-smoothstep(.48,.85,eye.w));
   float2 drift=rotate(p,-.37)*(.54-.10*sin(eye.w*TAU))+float2(.008*transit.z,.05);
   float2 fog=grain(drift+g*.21).rg;
   float ink=grain(drift*2.7+fog*.18).r;
   float eddy=abs(drift.y-.11+(fog.g-.5)*.51);
   sky+=m*exp(-eddy*6.)*lerp(float3(.03,.16,.28),float3(.32,.08,.23),fog.r)*ink*ink;
 }
 return float4(sky,1);
}
float mixTrail(float d){return 6.+36.*d*d*d;}
Vertex vsStars(uint id:SV_VertexID,uint i:SV_InstanceID){
 Vertex o;
 float2 uv=quad(id)*2-1;
 o.uv=uv;
 float a=random(i*6+1), b=random(i*6+2), c=random(i*6+3), d=random(i*6+4);
 float2 offset;
 float3 rgb;
 float radius;
 float4 anchor;
 if(i<(uint)counts.x){
   // Peripheral star field at many depths, projected from a deep volume.
   // Periodic meteor trails. They are behind the planetary system.
   if(i<3 && counts.x>300.){
      float phase=frac(clockTime*.063+float(i)/3.);
      float intensity=saturate(sin(saturate(phase*8.)*PI));
      float2 dir=normalize(float2(-1.,-.53));
      float2 where=float2(-.76+.79*i,.91-.48*i)+dir*phase*4.;
      float2 tail=dir*uv.x*86+float2(-dir.y,dir.x)*uv.y*2.;
      o.pos=float4(where+tail*2/viewport.xy,.97,1);
      o.light=float4(float3(.65,.84,1)*intensity,-1.);
      return o;
   }
   float dist=1.15+4.*c;
   float2 space=(float2(a,b)-.5)*dist;
   space+=float2(eye.x*.14,eye.y*.13)+float2(.002,-.0006)*clockTime;
   space=(frac(space/dist+.5)-.5);
   float drift=1+log2(max(.3,eye.z))*.11/dist;
   float travel=smoothstep(0,1,eye.w);
   if(eye.w<1.){
       float fly=1.-smoothstep(.61,.99,eye.w);
       space=rotate(space, .15*fly)*lerp(1.,.45+1.52*frac(c+.138*transit.z),fly);
   }
   float2 delta=space*2*lerp(drift,1.,transit.x)*lerp(1.13,1.,travel);
   // The streaks keep travelling in one direction through the handoff.
   // Stars wrap beyond the visible corners; the return path runs backwards.
   if(transit.y>0. && transit.y<2.){
      float distance=max(length(delta),.0001);
      float travelled=frac(distance/1.76+transit.y*.5)*1.76;
      delta=rotate(delta,transit.x*.13)*(travelled/distance);
   }
   delta+=(focus.xy/viewport.xy-.5)*.24/dist*(1.-transit.x);
   anchor=float4(delta*float2(1,-1),.98,1);
   radius=1.2+2.5*pow(d,9)+5.5*pow(d,130);
   float twinkle=.82+.18*sin(2*clockTime+TAU*b);
   rgb=lerp(float3(.43,.64,1),float3(1,.79,.63),pow(a,3))*(.45+.7*d)*twinkle;
   float stretch=(sin(PI*eye.w)*mixTrail(d)+transit.x*transit.x*(18.+41.*d))*length(delta);
   rgb=lerp(rgb,rgb*float3(.58,.68,1.4),transit.x);
   radius*=1.-transit.x*.4;
   float2 dir=normalize(delta*float2(viewport.x,-viewport.y)+.001);
   offset=dir*uv.x*(radius+stretch)+float2(-dir.y,dir.x)*uv.y*radius;
 }else{
   uint j=i-(uint)counts.x;
   bool main=j<(uint)counts.y;
   uint galaxy=main?0:1+(j-(uint)counts.y)/(uint)counts.z;
   uint index=main?j:(j-(uint)counts.y)%(uint)counts.z;
   float key=random(galaxy+61);
   float rad=pow(max(.0001,a),.83);
   float thickness=(random(i*6+5)+b+d-1.5);
   float theta=(index%3)*TAU/3+log(.14+rad)*4.5+(b-.5)*1.24;
   theta+=.17*sin(15*rad+key*10)+.14*sin(rad*34+index%3);
   theta+=clockTime*(.135+key*.065)+.22*sin(clockTime*.37+rad*6.)+key*27;
   if(index%5==1)theta=c*TAU+clockTime*.055;
   float3 star=float3(cos(theta)*rad,thickness*(.042+.138*exp(-rad*11)),sin(theta)*rad);
   float3 col=galaxy%3==1?float3(.45,.73,1.):galaxy%3==2?float3(1.,.51,.27):float3(.72,.37,1.);
   if(main)col=lerp(float3(.29,.64,1.),float3(.64,.42,1.),.5+.47*sin(theta*2+rad*3));
   rgb=lerp(float3(1,.69,.38),col,smoothstep(.015,.38,rad));
   float sz=viewport.z*eye.z;
   if(main){
     star.xy=rotate(star.xy,-.14);
     anchor=project(camera(star*1.36));
   }else{
     float2 place=galaxy==1?float2(-.34,-.32):galaxy==2?float2(.35,-.28):galaxy==3?float2(-.38,.29):galaxy==4?float2(.34,.34):galaxy==5?float2(.13,-.41):float2(-.17,.40);
     float distance=2.+key*3.;
     float2 parallax=float2(.10*sin(eye.x+galaxy)-.10*sin((float)galaxy),.07*(eye.y-.48))*(3/distance);
     place=place*(1+log2(max(.33,eye.z))*.13)+parallax;
     place+=(focus.xy/viewport.xy-.5)*.3/distance;
     star.yz=rotate(star.yz,-.16-(galaxy%3)*.36-eye.y*.23);
     star.xy=rotate(star.xy,galaxy*1.37+eye.x*.23);
     float3 loc=float3(place*viewport.xy*distance,0)+star*viewport.z*(.82+.96*key);
     float w=distance-loc.z/(viewport.z*6);
     anchor=float4(loc.xy/viewport.xy*float2(2,-2),.92*w,w);
     sz=viewport.z*.44;
   }
   float level=main?counts.y/7200.:counts.z/860.;
   float strength=rsqrt(level);
   float rim=1-smoothstep(.60,1.,rad);
   if(index<3){
      float3 hot=main?float3(1.,.68,.37):lerp(float3(1,.71,.46),col,.65);
      radius=sz*(index==0?.59:index==1?.205:.071);
      rgb=hot*(index==0?.46:index==1?.9:1.55);
      if(!main)rgb*=.7;
   }else if(index%4==0){
      radius=(.065+.122*d)*sz;
      rgb*=rim*.051*strength*strength;
   }else{
      radius=(.004+.009*c*c+.010*pow(d,24))*sz;
      rgb*=strength*rim*(.28+d*.68);
      rgb*=.86+.14*sin(clockTime*2.+b*51.);
   }
   if(!main)rgb*=.84;
   rgb*=(1.-smoothstep(.0,.90,transit.x))*smoothstep(.44,.67,eye.w);
   if(index<3){
     if(main)anchor=project(0);
     else anchor.xy-=star.xy*viewport.z*(.82+.96*key)/viewport.xy*float2(2,-2);
   }
   offset=uv*max(radius,.8);
 }
 o.pos=anchor;
 o.pos.xy+=offset*2/viewport.xy*anchor.w;
 o.light=float4(rgb,radius);
 return o;
}
float4 psStars(Vertex f):SV_TARGET{
 if(f.light.w<0.)return float4(f.light.rgb*pow(saturate(.5+f.uv.x*.5),2)*exp(-4*f.uv.y*f.uv.y),0);
 float r=dot(f.uv,f.uv);
 float a=exp2(-7*r)*saturate(1-r);
 if(f.light.w>5&&f.light.w<15)a+=.15*exp2(-90*abs(f.uv.x*f.uv.y))*saturate(1-r);
 return float4(f.light.rgb*a,0);
}
struct Surface{float4 pos:SV_POSITION;float3 n:NORMAL;float2 uv:TEXCOORD0;nointerpolation uint idx:TEXCOORD1;};
float3 tilt(float3 p,Body body){
 p.xy=rotate(p.xy,body.tint.w);
 p.yz=rotate(p.yz,.12*sin(body.material.y*31));
 if(body.fx.y>.5){p.yz=rotate(p.yz,-.35);return p;}
 return camera(p);
}
float4 place(Body b,float3 local){
 if(b.fx.y<.5)return project(b.center.xyz+local);
 float d=b.center.z-local.z;
 return float4((b.center.xy+local.xy)*float2(viewport.y/viewport.x,-1)*2.08,d*.32-.035,d);
}
float3 sun(Body b){
 if(b.fx.y>.5)return normalize(float3(-b.center.x*.52,-.65,.18));
 return normalize(float3(-.57-.40*b.center.x,-.74-b.center.y*.21,.34-b.center.z*.18));
}
Surface vsBody(uint id:SV_VertexID,uint i:SV_InstanceID){
 Body body=bodies[i];Surface o;
 uint res=(uint)focus.z;
 float2 uv=(float2((id/6)%res,(id/6)/res)+quad(id%6))/float2(res,res/2);
 float2 a=uv*float2(TAU,PI)-float2(0,PI*.5);
 float3 n=float3(cos(a.x)*cos(a.y),sin(a.y),sin(a.x)*cos(a.y));
 float seed=body.material.y;
 float spin=seed*TAU+clockTime*(.16+.19*seed);
 spin+=body.fx.x*(body.material.x==0.?1.21:body.material.x==4.?-.73:.28);
 n.xz=rotate(n.xz,spin);
 o.n=tilt(n,body);
 float shape=1.;
 if(body.material.x==7. && body.fx.z==0.)shape+=.048*sin(5.*n.x+seed*31.)*cos(7.*n.z)+.037*cos(n.y*12.+seed*18.);
 o.pos=place(body,body.center.w*shape*o.n);
 o.uv=uv;o.idx=i;return o;
}
float4 psBody(Surface f):SV_TARGET{
 Body b=bodies[f.idx];
 float3 n=normalize(f.n);
 float seed=b.material.y;
 float3 light=sun(b);
 float3 view=normalize(float3(-b.center.xy, b.fx.y>.5 ? b.center.z : 7.-b.center.z));
 float facing=saturate(dot(view,n));
 float day=dot(n,light);
 float2 uv=f.uv+float2(seed,.17*seed);
 float4 g=grain(uv);
 float4 detail=grain(uv*float2(5,3)+.043*g.rg);
 float2 sampleCoord=uv*float2(2,1);
 float4 topo=relief.SampleLevel(wrapSampler,sampleCoord+0.006*detail.rg,0);
 float weather=grain(uv+float2(.012*clockTime,0)+g.rg*.065).r;
 float land=.65*g.g+.22*detail.r+.13*g.b;
 float latitude=abs(f.uv.y-.5)*2;
 float3 paint=b.tint.rgb;
 float3 albedo=paint;
 float3 emission=0;
 float spec=0;
 float height=0.;
 float cloud=0.;
 float steam=0.;
 uint kind=(uint)b.material.x;
 // Filter out unresolved surface detail on minor moons.
 float lod=smoothstep(8.,45.,b.center.w*viewport.z*eye.z);
 if(b.fx.y>.5)lod=1.;
 if(kind==0){
    // Twisted jet streams surrounding two persistent superstorms.
    float2 q=uv;
    float eyeWall=0;
    for(int s=0;s<2;s++){
       float2 dp=float2(frac(q.x+.34+s*.49)-.5,f.uv.y-.40-.21*s);
       float2 size=float2(9.+s*4.,16.+s*6.);
       float dist=length(dp*size);
       float vortex=exp(-dist*dist*1.35);
       q+=(rotate(dp*size,vortex*4.9)-dp*size)/size;
       eyeWall+=vortex*(.62+.38*sin(27.*dist+detail.r*3.));
    }
    float band=q.y+.008*sin(12.566*q.x+seed*10.)+.017*(g.r-.5)+.011*(detail.r-.5);
    float4 flow=grain(float2(q.x*2.+.004*clockTime,band*9.));
    float broad=.5+.5*sin(band*43.+seed*17.+flow.r*2.7);
    float thin=.5+.5*sin(band*187.+flow.r*6.);
    float dye=saturate(.38*broad+.23*thin+.84*flow.g-.25);
    float3 shadow=lerp(float3(.09,.045,.22),float3(.21,.105,.32),seed);
    float3 rich=lerp(float3(.34,.20,.75),float3(.73,.39,.69),seed);
    albedo=lerp(shadow,rich,smoothstep(.04,.60,dye));
    albedo=lerp(albedo,float3(1,.82,.67),smoothstep(.46,.79,dye));
    albedo=lerp(albedo,float3(1.15,1.08,1.05),smoothstep(.67,.89,flow.r+.16*thin));
    albedo=lerp(albedo,float3(1.15,.42,.18),saturate(eyeWall));
    height=flow.r*.012;
 }else if(kind==2){
    // A red plasma world. Bright filaments trace the boundary of each cell.
    float4 plume=relief.SampleLevel(wrapSampler,sampleCoord+g.rg*.095+float2(.008,-.01)*clockTime,0);
    float flares=pow(plume.a,3.)*weather;
    float energy=saturate(.6*g.r+.46*plume.b+.3*detail.r-.23);
    albedo=lerp(float3(.17,.007,.08),float3(1.05,.27,.39),energy);
    emission=lerp(float3(.31,.005,.12),float3(1.14,.31,.52),energy*energy);
    emission+=float3(1.,.66,.35)*(flares*.84+exp(-plume.g*17.)*.45);
    emission+=pow(1.-facing,3.)*float3(.62,.085,.21);
 }else if(kind==1||kind==3){
    float terrain=land+.08*latitude+.07*(topo.b-.5);
    float sea=(kind==1?.55:.49)+.034*(seed-.5);
    float coast=terrain-sea;
    float ground=smoothstep(-.006,.006,coast);
    float forest=kind==3?1.:0.;
    float3 deep=lerp(float3(.008,.045,.22),float3(.01,.14,.21),forest);
    float3 water=lerp(deep,float3(.016,.36,.68),smoothstep(-.20,-.025,coast));
    water=lerp(water,float3(.093,.82,.86),smoothstep(-.037,.001,coast));
    float3 plains=lerp(float3(.06,.27,.14),float3(.47,.67,.24),saturate(detail.g*1.46));
    plains=lerp(plains,float3(.81,.56,.27),smoothstep(.48,.76,g.r)*(1.-forest*.78));
    plains=lerp(plains,float3(.95,.83,.54),.65*(1.-smoothstep(0.,.04,coast)));
    float ridge=topo.b*smoothstep(.02,.24,coast);
    plains=lerp(plains,float3(.97,.98,1.),smoothstep(.56,.81,ridge));
    albedo=lerp(water,plains,ground);
    albedo=lerp(albedo,float3(.85,.96,1),smoothstep(.79,.88,latitude+.10*detail.r));
    // Clouds advect independently. Shift their mask sunward to cast shadows.
    float2 wind=sampleCoord+float2(.015*clockTime,0);
    float2 v=float2(frac(wind.x*.5)-.5,f.uv.y-.61);
    v.x*=2.;
    wind+=rotate(v,4.*exp(-dot(v,v)*85.))-v;
    wind+=grain(wind*.5).rg*.12;
    float4 clouds=grain(wind);
    float wisp=relief.SampleLevel(wrapSampler,wind+clouds.rg*.04,0).a;
    cloud=smoothstep(.47,.74,.72*clouds.r+.19*wisp+.12*clouds.g)*(1.-.39*forest);
    float shade=grain(wind+float2(.007,-.005)).r;
    albedo*=1.-.46*smoothstep(.51,.68,shade);
    albedo=lerp(albedo,1.14,cloud);
    height=(ridge*.096+topo.r*.026)*ground*(1.-cloud)+.016*cloud;
    float lights=smoothstep(.76,.92,detail.a)*smoothstep(.45,.65,g.r)*ground*(1.-cloud);
    emission=float3(1,.58,.21)*lights*saturate(-day*5.)*1.1;
    if(kind==3){
        emission+=float3(.04,.85,.58)*exp(-abs(coast)*138.)*(.46+.33*sin(8.*g.r+clockTime));
        float curtain=exp(-abs(latitude-.57-.12*weather)*21.)*detail.g;
        emission+=float3(.04,.82,.37)*curtain*saturate(.6-day);
    }
    spec=(1.-ground)*(1.-cloud);
 }else if(kind==6){
    float cracks=topo.g;
    if(b.fx.w==0. && seed>.53)cracks=relief.SampleLevel(wrapSampler,uv*float2(5.,3.)+g.rg*.035,0).g;
    float fissure=abs(land-.51);
    float lava=exp(-fissure*62.)*.79+exp(-cracks*21.)*.87;
    float fresh=smoothstep(.52,.75,g.r)*pow(1.-cracks,.75);
    float heat=saturate(lava+fresh*(.34+seed*.74));
    float3 rock=lerp(float3(.055,.041,.067),float3(.39,.166,.101),detail.g);
    albedo=rock*(.25+.94*topo.b);
    emission=float3(1.,.115,.012)*heat*1.45+float3(1.1,.84,.21)*pow(heat,4.);
    emission*=.94+.14*sin(clockTime*2.+g.r*21.);
    height=.076*topo.b+.086*smoothstep(0.,.2,cracks)-.053*heat;
    steam=heat;
 }else if(kind==5){
    float rift=topo.g;
    float ridge=pow(topo.b,1.6);
    float frost=saturate(g.g+ridge*.63-.11);
    albedo=lerp(float3(.024,.068,.36),float3(.49,.78,.96),frost);
    albedo=lerp(albedo,float3(1.,1.,1.24),smoothstep(.39,.75,frost*topo.r+ridge*.45));
    float fissure=exp(-rift*26.);
    albedo*=.41+.59*smoothstep(.005,.15,rift);
    emission=float3(.12,.7,1.3)*fissure*(.53+.68*weather);
    height=.12*ridge+.08*topo.r-.05*fissure;
    spec=.72;
 }else{
    float dune=.5+.5*sin(f.uv.y*91.+g.r*9.+detail.g*3.);
    float sand=saturate(land*.62+.55*topo.r+.13*dune-.14);
    float3 rust=lerp(float3(.29,.103,.025),float3(.86,.42,.085),smoothstep(.12,.54,sand));
    albedo=lerp(rust,float3(1.,.89,.52),smoothstep(.43,.75,sand));
    if(kind==7)albedo=lerp(float3(.16,.15,.23),float3(.79,.81,.94),sand);
    height=.072*topo.r+.016*topo.b+.004*dune;
    // Unclassified directories use a family of silvery moons with an
    // individual geology. The UI category remains unchanged.
    if(kind==7 && b.fx.z>0.){
        if(b.fx.z==1.){
            float veins=sin(29.*land+topo.b*8.);
            albedo=lerp(float3(.14,.11,.21),float3(.88,.63,.54),saturate(g.g+veins*.21));
            emission=float3(.54,.21,.08)*pow(saturate(veins),7.);
        }else if(b.fx.z==2.){
            float jets=.5+.5*sin(f.uv.y*79.+g.r*6.);
            albedo=lerp(float3(.085,.18,.39),float3(.51,.91,1.),saturate(.51*jets+weather*.73));
            height=.004*g.g;
        }else if(b.fx.z==3.){
            float gas=smoothstep(.33,.6,g.r+.12*topo.a);
            albedo=lerp(float3(.22,.067,.37),float3(.78,.68,.98),gas);
            emission=float3(.12,.06,.37)*exp(-topo.g*12.);
            height=.015*topo.b;
        }else{
            float straits=abs(land-.53);
            albedo=lerp(float3(.09,.17,.23),float3(.48,.89,.73),smoothstep(.31,.76,weather));
            emission=float3(.09,.63,.62)*exp(-straits*54.);
        }
    }
 }
 // Screen derivatives of the local elevation give the normal perturbation
 // in the tangent plane without a UV tangent seam.
 float3 du=ddx(n),dv=ddy(n);
 float3 dx=cross(dv,n),dy=cross(n,du);
 float det=dot(du,dx);
 float3 slope=sign(det)*(ddx(height)*dx+ddy(height)*dy)/max(1.e-8,abs(det));
 float3 normal=normalize(n-slope*(.17*lod*smoothstep(.04,.31,facing))/(1.+length(slope)*.21));

 // Material reactions only run for the body under the pointer.
 if(b.fx.x>.001){
    float t=clockTime*2.7+seed*24.;
    float3 accent=0.;
    if(kind==1){
        float dist=length(n.xy-float2(-.28,-.21));
        float waves=pow(saturate(sin(29.*dist-2.*t-9.*b.fx.x)),6);
        accent=float3(.12,.75,1)*waves*.48*(1.-smoothstep(.4,1.34,dist));
    }else if(kind==6){
        float veins=exp(-abs(land-.5)*35.);
        accent=float3(1,.31,.035)*veins*(1.9+.74*sin(t*2.+n.y*6.));
    }else if(kind==5){
        float glint=exp(-abs(n.x-.58*n.y-sin(t*.83+3.*b.fx.x))*10.);
        accent=float3(.32,.85,1)*(glint+.84*exp(-abs(land-.5)*67.));
    }else if(kind==3){
        float wave=sin(n.x*8.+weather*3.+t)*.18;
        accent=lerp(float3(.03,1,.54),float3(.27,.44,1),weather)*exp(-abs(n.y+.57+wave)*6.);
    }else if(kind==2){
        accent=float3(1,.13,.46)*(.3+.23*sin(4*t+3.*n.x))*smoothstep(.29,.83,weather);
    }else if(kind==4){
        accent=float3(1.,.51,.1)*pow(saturate(sin(t+g.r*46.+n.y*3)),18)*.39;
    }else if(kind==0){
        accent=float3(.68,.35,1)*pow(saturate(cos(f.uv.y*48.-t)),5.)*.26;
    }
    emission+=accent*b.fx.x;
 }
 float variation=sin(seed*123.);
 albedo*=1.+float3(.11*variation,.09*cos(seed*47),-.09*variation);
 float occlusion=1.;
 if(b.material.z>1.){
    float3 axis=tilt(float3(0,1,0),b);
    float hit=-dot(n,axis)/(dot(light,axis)+.0001);
    float rr=length(n+light*hit);
    if(hit>0. && rr>1.19 && rr<b.material.z)occlusion*=.47+.16*sin(rr*85.);
 }
 float diffuse=dot(normal,light);
 float dusk=smoothstep(-.18,.16,day);
 float3 key=albedo*(float3(.048,.057,.118)+1.11*pow(saturate(diffuse+.05),.76)*dusk*occlusion);
 float3 sky=lerp(paint,float3(.62,.85,1.),.29);
 if(kind==1)sky=float3(.14,.55,1.14);
 if(kind==6)sky=float3(1.,.24,.043);
 float rim=pow(1.-facing,3.);
 float dayGlow=saturate(day+.29);
 float3 scatter=sky*(.25+1.54*dayGlow)*rim;
 scatter+=sky*.15*pow(1.-facing,1.3);
 scatter+=float3(1.,.36,.1)*exp(-abs(day+.035)*12.)*pow(1.-facing,1.7)*.53;
 float3 halfVector=normalize(light+view);
 float glint=pow(saturate(dot(normal,halfVector)),73.);
 float3 result=key+emission+scatter+float3(.005,.007,.022);
 result+=spec*(glint*1.08+.14*pow(saturate(dot(n,halfVector)),13))*dusk;
 result+=saturate((b.material.w-1.)*.58)*(.034*paint+sky*rim*.31);
 return float4(result/(1.+.46*max(result-.68,0.)),1);
}
Surface vsRing(uint id:SV_VertexID,uint i:SV_InstanceID){
 Surface o;Body body=bodies[i];
 float2 uv=quad(id%6);
 float a=((id/6)+uv.x)*TAU/128;
 float r=lerp(1.19,body.material.z,uv.y);
 float3 radial=tilt(float3(cos(a),0,sin(a)),body);
 o.pos=place(body,body.center.w*radial*r);
 if(body.material.z<=1)o.pos=float4(0,0,0,1);
 o.n=radial*r;o.uv=float2(a,uv.y);o.idx=i;return o;
}
float4 psRing(Surface f):SV_TARGET{
 float t=f.uv.y;
 Body b=bodies[f.idx];
 float3 l=sun(b);
 float shadow=length(f.n-l*min(0,dot(f.n,l)));
 float grooved=grain(float2(t*4.5,b.material.y)).r;
 float bands=.63+.11*sin(t*34.)+.22*grooved+.07*sin(217.*t)+.026*sin(524.*t);
 float gap=smoothstep(.018,.04,abs(t-.68))*smoothstep(.004,.015,abs(t-.37))*smoothstep(.005,.016,abs(t-.84));
 float alpha=saturate(bands)*gap*smoothstep(0,.15,t)*(1-smoothstep(.91,1,t));
 float3 c=lerp(b.tint.rgb,float3(1,.83,.62),.44+.25*sin(10.*t)+.17*grooved);
 c*=.81+.41*grooved;
 if(b.material.x==4.){alpha*=.36+.5*grooved;c*=.94;}
 float gleam=pow(saturate(cos(2.*f.uv.x-4.*clockTime-4.*b.fx.x)),15.);
 c+=b.fx.x*(gleam*1.3+.14)*lerp(b.tint.rgb,1.,.57);
 return float4(c*alpha*(.24+.84*smoothstep(.89,1.05,shadow)),alpha);
}
Vertex vsHalo(uint id:SV_VertexID,uint i:SV_InstanceID){
 Body body=bodies[i];Vertex o;
 o.uv=quad(id)*2-1;
 o.pos=place(body,float3(o.uv*body.center.w*1.98,0));
 o.light=float4(body.tint.rgb,i);
 return o;
}
float4 psHalo(Vertex f):SV_TARGET{
 float r=length(f.uv)*1.98;
 Body b=bodies[(uint)(f.light.w+.5)];
 float lit=saturate(dot(normalize(f.uv+.0001),sun(b).xy)+.23);
 float glow=(.52*exp(-abs(r-1)*23)+.14*exp(-abs(r-1)*4.6))*(.34+lit);
 float pulse=.57+.13*sin(clockTime*2.8);
 float3 color=f.light.rgb;
 if(b.material.x==2. || b.material.x==6.){
    float active=b.material.x==2.?1.:.42;
    float4 fil=grain(f.uv*1.71+clockTime*.035);
    float corona=exp(-abs(r-1.-fil.r*.15)*12.)*pow(fil.g,2.);
    glow+=active*corona*1.47;
 }
 return float4(color*glow*(1.+b.material.w*pulse),0);
}
Vertex vsOrbit(uint id:SV_VertexID,uint i:SV_InstanceID){
 Vertex o;
 float2 uv=quad(id%6);
 float a=((id/6)+uv.x)*TAU/192;
 float radius=i==0?1.35:i==1?1.73:2.22;
 o.pos=project(camera(float3(cos(a)*radius,0,sin(a)*radius)));
 float3 tangent=camera(float3(-sin(a),0,cos(a)));
 float2 dir=normalize(tangent.xy*float2(1,-1)+o.pos.xy*tangent.z/(7*o.pos.w)+.00001);
 o.pos.xy+=float2(-dir.y,dir.x)*(2*uv.y-1)*2.5/viewport.xy*o.pos.w;
 o.uv=float2(a,uv.y);o.light=i;return o;
}
float4 psOrbit(Vertex f):SV_TARGET{
 float pulse=pow(saturate(cos(f.uv.x-clockTime*.41+f.light.x*2)),60);
 return float4(float3(.51,.68,.94)*(.195+.39*pulse)*smoothstep(.63,.91,eye.w)*(1.-transit.x)*saturate(1-abs(f.uv.y*2-1)),0);
}
