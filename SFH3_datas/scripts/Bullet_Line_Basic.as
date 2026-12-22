package
{
   import flash.geom.Point;
   
   public class Bullet_Line_Basic extends Bullet
   {
      
      private var newLine:Boolean;
      
      private var linePath:Array;
      
      public function Bullet_Line_Basic(_game:Game, _unit:Unit, _rotation:Number, _x:Number, _y:Number, _dist:Number, _gun:Stats_Guns, _extra:Object = null)
      {
         var i:uint = 0;
         super(_game,_unit,_rotation,_x,_y,_dist,_gun,true,_extra);
         for(i = 0; i < uint(maxDist / 10); i++)
         {
            x += xVel;
            y += yVel;
            if(hitObject = hitTestAll())
            {
               break;
            }
         }
         doHitEffect();
         curDist = Math.round(UT.getDist(ox,oy,x,y));
         this.linePath = new Array();
         if(stats.params[0])
         {
            for(i = uint(UT.irand(0,100)); i < curDist; i += UT.irand(50,250))
            {
               this.linePath.push(new Point(ox + UT.xMoveToRot(rotation,i),oy + UT.yMoveToRot(rotation,i)));
            }
         }
         else
         {
            this.linePath.push(new Point(ox,oy));
         }
         for(var j:uint = 0; j < (stats.params.length - 1) / 3; j++)
         {
            this.newLine = true;
            game.lineCont.graphics.lineStyle(stats.params[j * 3 + 1],stats.params[j * 3 + 2],stats.params[j * 3 + 3]);
            for(i = 0; i < this.linePath.length; i++)
            {
               if(this.newLine)
               {
                  game.lineCont.graphics.moveTo(this.linePath[i].x,this.linePath[i].y);
               }
               else
               {
                  game.lineCont.graphics.lineTo(this.linePath[i].x,this.linePath[i].y);
               }
               this.newLine = !this.newLine;
            }
            if(!this.newLine)
            {
               game.lineCont.graphics.lineTo(x,y);
            }
         }
         removeMe();
      }
      
      public function EnterFrame() : void
      {
      }
   }
}

