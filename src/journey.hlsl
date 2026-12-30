// Instanced spiral arms for the opening flight. Stars are positioned in
// eye space, so the lens crosses both the near and far sides of each arm.
Vertex vsJourney(uint id:SV_VertexID,uint i:SV_InstanceID) {
    Vertex o;
    uint steps=focus.w==0?1600:focus.w==1?4650:6800;
    uint disk=i/steps;
    uint j=i%steps;
    float2 uv=quad(id)*2.-1.;
    float4 rnd=float4(random(i+919),random(i+16211),random(i+6609),random(i+100137));
    float a=pow(max(.0001,rnd.x),.86);
    float theta=(j%3)*TAU/3.+log(.146+a)*4.37+(rnd.z-.5)*.69;
    theta+=.154*sin(a*22.+j%3)+.11*sin(a*62.+rnd.z*2.)+.063*clockTime;
    if(j%5==1)theta+=rnd.y*TAU;
    float thickness=(rnd.w+rnd.y+random(i+6262)-1.5)*(.055+.19*exp(-a*6.));
    float3 pos=float3(cos(theta)*a,sin(theta)*a,thickness);
    pos.yz=rotate(pos.yz,disk==0?.74:-.82);
    pos.xy=rotate(pos.xy,disk==0?-.44:.38);
    float3 core=disk==0?float3(2.28,-1.47,6.6):float3(-1.97,1.05,15.9);
    pos=core+pos*(disk==0?4.15:5.9);
    if(j<3)pos=core;
    pos-=float3(transit.w,0.,transit.z);
    float3 arm=disk==0?lerp(float3(.29,.50,1),float3(.74,.37,1),rnd.z):
                          lerp(float3(.18,.84,1),float3(1,.31,.52),rnd.z);
    float3 rgb=lerp(float3(1,.61,.29),arm,smoothstep(.03,.46,a));
    float size;
    float power=rsqrt(4600./steps);
    if(j<3){
        size=(j==0?1.39:j==1?.52:.18);
        rgb=float3(1.,.55,.27)*(j==0?.45:j==1?.92:1.75);
    }else if(j%5==0){
        size=.11+.31*rnd.w;
        rgb*=.112/(power*power);
    }else{
        size=.007+.012*rnd.y+.043*pow(rnd.w,30);
        rgb*=(.34+.84*rnd.w)/power;
    }
    float d=max(.04,pos.z);
    rgb*=smoothstep(.06,.68,pos.z)*(1.-smoothstep(.74,1.,a)*step(3.,float(j)));
    float2 ratio=float2(viewport.y/viewport.x,-1.);
    float2 ray=normalize(pos.xy+.001);
    float stretch=smoothstep(.0,.11,eye.w)*saturate((4.8-d)*.27);
    float2 q=uv;
    if(j>=3 && j%5!=0)q=ray*uv.x*(1.+5.*stretch)+float2(-ray.y,ray.x)*uv.y;
    float2 xy=pos.xy+q*size;
    o.pos=float4(xy*ratio*2.08,d*.32-.035,d);
    o.uv=uv;
    o.light=float4(rgb,size*viewport.y/d);
    return o;
}
