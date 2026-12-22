package
{
   public class Bullet_Line_Sniper extends Bullet
   {
      
      private var linePath:Array;
      
      private var alpha:Number = 1;
      
      public function Bullet_Line_Sniper(_game:Game, _unit:Unit, _rotation:Number, _x:Number, _y:Number, _dist:Number, _gun:Stats_Guns, _extra:Object = null)
      {
         var i:uint = 0;
         super(_game,_unit,_rotation,_x,_y,_dist,_gun,false,_extra);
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
         var rMin:Number = stats.params[0] ? 0.2 : -0.2;
         var rMax:Number = stats.params[0] ? 0.5 : 0.2;
         this.linePath = new Array();
         this.linePath.push({
            "x":ox,
            "y":oy,
            "lift":UT.rand(rMin,rMax)
         });
         for(i = 0; i < curDist; i += 30)
         {
            this.linePath.push({
               "x":ox + UT.xMoveToRot(rotation,i),
               "y":oy + UT.yMoveToRot(rotation,i),
               "lift":UT.rand(rMin,rMax)
            });
         }
         this.linePath.push({
            "x":x,
            "y":y,
            "lift":UT.rand(rMin,rMax)
         });
         for(var j:uint = 0; j < (stats.params.length - 1) / 3; j++)
         {
            game.lineCont.graphics.lineStyle(stats.params[j * 3 + 1],stats.params[j * 3 + 2],stats.params[j * 3 + 3]);
            for(i = 0; i < this.linePath.length; i++)
            {
               if(i == 0)
               {
                  game.lineCont.graphics.moveTo(this.linePath[i].x,this.linePath[i].y);
               }
               else
               {
                  game.lineCont.graphics.lineTo(this.linePath[i].x,this.linePath[i].y);
               }
            }
         }
      }
      
      public function EnterFrame() : void
      {
         var i:uint = 0;
         this.alpha -= 0.03;
         i = 0;
         while(i < this.linePath.length)
         {
            this.linePath[i].y -= this.linePath[i].lift;
            i++;
         }
         for(var j:uint = 0; j < (stats.params.length - 1) / 3; j++)
         {
            game.lineCont.graphics.lineStyle(stats.params[j * 3 + 1],stats.params[j * 3 + 2],stats.params[j * 3 + 3] * this.alpha);
            for(i = 0; i < this.linePath.length; i++)
            {
               if(i == 0)
               {
                  game.lineCont.graphics.moveTo(this.linePath[i].x,this.linePath[i].y);
               }
               else
               {
                  game.lineCont.graphics.lineTo(this.linePath[i].x,this.linePath[i].y);
               }
            }
         }
         if(this.alpha <= 0)
         {
            removeMe();
         }
      }
   }
}

