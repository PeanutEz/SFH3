package
{
   import flash.geom.Point;
   
   public class Bullet_Line_Zapper extends Bullet
   {
      
      private var alpha:Number = 1;
      
      private var line1:Array;
      
      private var line2:Array;
      
      private var strength:Number;
      
      public function Bullet_Line_Zapper(_game:Game, _unit:Unit, _rotation:Number, _x:Number, _y:Number, _dist:Number, _gun:Stats_Guns, _extra:Object = null)
      {
         var i:uint = 0;
         var len:uint = 0;
         super(_game,_unit,_rotation,_x,_y,_dist,_gun,false,_extra);
         this.line1 = [new Point(ox,oy)];
         this.line2 = [new Point(ox,oy)];
         for(i = 0; i < uint(maxDist / 10); i++)
         {
            x += xVel;
            y += yVel;
            this.line1.push(new Point(x + UT.rand(-1,1),y + UT.rand(-1,1)));
            this.line2.push(new Point(x + UT.rand(-1,1),y + UT.rand(-1,1)));
            if(hitObject = hitTestAll())
            {
               break;
            }
         }
         curDist = UT.getDist(ox,oy,x,y);
         doHitEffect();
         if(!hitObject)
         {
            this.alpha = 0.8;
            len = this.line1.length;
            for(i = 1; i < len; i++)
            {
               this.line1[i].x += UT.rand(i * -1,i * 1);
               this.line1[i].y += UT.rand(i * -1,i * 1);
               this.line2[i].x += UT.rand(i * -1,i * 1);
               this.line2[i].y += UT.rand(i * -1,i * 1);
            }
            this.strength = 1.7;
         }
         else
         {
            this.strength = ((maxDist - curDist) / maxDist + 0.1) * 5;
         }
      }
      
      public function EnterFrame() : void
      {
         var i:uint = 0;
         game.lineCont.graphics.lineStyle(3 * this.strength,stats.params[0],this.alpha * 0.5);
         game.lineCont.graphics.moveTo(this.line1[0].x,this.line1[0].y);
         for(i = 1; i < this.line1.length; i++)
         {
            this.line1[i].x += UT.rand(-1,1);
            this.line1[i].y += UT.rand(-1,1);
            game.lineCont.graphics.lineTo(this.line1[i].x,this.line1[i].y);
         }
         game.lineCont.graphics.lineStyle(2 * this.strength,stats.params[1],this.alpha * 0.8);
         game.lineCont.graphics.moveTo(this.line2[0].x,this.line2[0].y);
         for(i = 1; i < this.line2.length; i++)
         {
            this.line2[i].x += UT.rand(-1,1);
            this.line2[i].y += UT.rand(-1,1);
            game.lineCont.graphics.lineTo(this.line2[i].x,this.line2[i].y);
         }
         removeMe();
      }
   }
}

