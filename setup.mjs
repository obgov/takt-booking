import {randomBytes} from 'node:crypto'
import {writeFileSync} from 'node:fs'
writeFileSync('.env', 'APP_KEY=base64:'+randomBytes(32).toString('base64')+'\nPOSTGRES_PASSWORD='+randomBytes(24).toString('hex')+'\nWEBHOOK_API_TOKEN='+randomBytes(32).toString('hex')+'\n',{flag:'wx',mode:0o600})
