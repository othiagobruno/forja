from PIL import Image
import numpy as np
textures='dirt sand stone snow wood planks brick concrete asphalt tiles lava'.split()
names='gold silver iron copper chrome plastic rubber glass neon grass'.split()+textures
def png(a):return Image.fromarray(np.clip(a.round(),0,255).astype('uint8'))
def sheet(images,w,size,bg=(41,43,48)):
 s=Image.new('RGB',(w*size,((len(images)+w-1)//w)*size),bg)
 for i,a in enumerate(images):s.paste(a.resize((size,size),1),(i%w*size,i//w*size))
 return s
if __name__=='__main__':
 review=[];check=[]
 for n in textures:
  a=np.array(Image.open(n+'.png').convert('RGB').resize((512,512),1),float)
  if n=='planks':
   for x in range(-6,6):
    t=min(1,(6-abs(x))/3)
    a[:,x]=a[:,x]*(1-t)+a[::-1,256+x]*t
  for axis in (0,1):
   b=a.swapaxes(0,axis)
   diff=(b[-1]-b[0])*.5
   smooth=sum(np.roll(diff,k,0) for k in range(-5,6))/11
   width=4 if n in ['brick','tiles','lava'] else 14
   for i in range(width):
    v=smooth*(1-i/width)**2*.86+(diff-smooth)*max(0,1-i/2)*.38
    b[i]+=v;b[-1-i]-=v
  img=png(a)
  img.save('out/textures/'+n+'.png')
  review.append(Image.fromarray(np.tile(np.asarray(img),(2,2,1))))
  check.append(Image.fromarray(np.tile(np.asarray(img),(3,3,1))))
 sheet(review,4,256).save('out/preview_tiles.png')
 sheet(check,4,384).save('check.png')
